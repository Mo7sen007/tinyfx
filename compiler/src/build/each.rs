//! # each
//!
//! Compile-time parsing for TinyFX `<each>` directives.
//!
//! Responsibilities: parse and validate `<each>` blocks, expand inner
//! components, replace blocks with deterministic containers, and collect
//! per-site metadata for code generation.
//!
//! This module does not implement runtime reconciliation, write output files,
//! or orchestrate build phases.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use anyhow::{Context, Result, bail};
use regex::Regex;

use super::codegen::{
    LoopSource, mustache_capture_re, parse_loop_source, site_id, triple_mustache_re, warn,
};
use super::component::{CompiledComponent, expand_component_tags};
use super::dependency_graph::collect_component_references;
use super::pages_util::{
    collect_dynamic_names, filter_non_directive_attrs, parse_attrs as parse_attrs_payload,
    parse_attrs_ordered as parse_attrs_ordered_payload, serialize_attrs_to_html,
};

/// Determines how list items are identified for reconciliation.
///
/// `Keyed` uses a named field on each item as the stable identity.
/// `Index` falls back to position and is suitable for primitives and
/// anonymous objects that do not expose a stable identifier.
#[derive(Debug, Clone, PartialEq)]
pub enum KeyStrategy {
    /// A named field on the item object is used as the key.
    /// `field_name` is the raw attribute value, for example `"id"`.
    Keyed { field_name: String },
    /// No key field is available and items are matched by index.
    ///
    /// This strategy updates by position and is not stable under reordering.
    Index,
}

/// The type of DOM mutation to perform for a template binding.
#[derive(Debug, Clone, PartialEq)]
pub enum BindingKind {
    /// Writes to `textContent`. Escaped by the browser — safe for user data.
    Text,
    /// Writes to `innerHTML` and renders markup. Opt in with `{{{field}}}`.
    Html,
    /// Writes to an attribute by name.
    Attribute(String),
}

/// A single resolved binding extracted from a loop template.
///
/// `field` is the loop-item field name (for example `"title"`).
/// `fx_index` is the numeric `data-fx` marker injected at compile time.
/// `kind` describes how generated update code mutates the selected node.
#[derive(Debug, Clone)]
pub struct TemplateBinding {
    pub field: String,
    pub fx_index: usize,
    pub kind: BindingKind,
    pub attr_template: Option<String>,
}

/// Everything known about one `<each>` site at compile time.
#[derive(Debug, Clone)]
pub struct EachSite {
    pub id: String,
    pub source: LoopSource,
    pub item_var: String,
    pub key_strategy: KeyStrategy,
    pub template_html: String,
    pub bindings: Vec<TemplateBinding>,
    pub dynamic_component_names: Vec<String>,
}

/// Parses all `<each>` blocks in an HTML string.
///
/// Replaces each block with a deterministic `<div data-each="...">`
/// placeholder and returns the transformed HTML plus collected [`EachSite`]
/// metadata for later TypeScript generation.
///
/// `scope_name` is used to build stable directive site IDs and should be the
/// page or component scope token already used by the caller.
///
/// # Errors
///
/// Returns an error when required attributes are invalid, when referenced
/// components are missing, when template expansion fails, or when an expanded
/// `<each>` body has more than one root element.
pub fn parse_each_blocks(
    html: &str,
    scope_name: &str,
    source_file: &str,
    component_registry: &HashMap<String, CompiledComponent>,
) -> Result<(String, Vec<EachSite>)> {
    let mut out = String::new();
    let mut cursor = 0usize;
    let mut index = 0usize;
    let mut sites = Vec::new();

    while let Some(span) = find_tag_span(html, "each", cursor) {
        out.push_str(&html[cursor..span.open_start]);

        let attrs = parse_attrs(&span.open_tag).with_context(|| {
            format!(
                "failed to parse <each> attributes in {}\n  → verify attribute quoting and the opening tag",
                source_file
            )
        })?;
        let of_attr = attrs.get("of").cloned().unwrap_or_default();

        // Catch `of="{results}"` — single curly braces are not binding syntax here.
        let trimmed_of = of_attr.trim();
        if trimmed_of.starts_with('{') && !trimmed_of.starts_with("{{") {
            let inner = trimmed_of
                .trim_start_matches('{')
                .trim_end_matches('}')
                .trim();
            bail!(
                "invalid <each> of attribute \"{}\" in {}\n  → single curly braces are not valid here\n  → use of=\"{}\" for a plain array or of=\"{}()\" for reactive signal updates",
                trimmed_of,
                source_file,
                inner,
                inner
            );
        }

        let source = parse_loop_source(&of_attr).with_context(|| {
            format!(
                "invalid <each> source in {}\n  → use signal(), an array identifier, a positive integer, or a range",
                source_file
            )
        })?;

        // Warn when a plain identifier is used — it mounts once without reactivity.
        if let LoopSource::Plain(ref expr) = source
            && is_identifier(expr.trim())
        {
            warn(&format!(
                "<each> of=\"{}\" in {} is a plain expression — renders once without reactivity\n  → use of=\"{}()\" to subscribe to signal updates",
                expr, source_file, expr
            ));
        }

        let item_var = attrs.get("as").cloned().ok_or_else(|| {
            anyhow::anyhow!(
                "<each> block missing `as` attribute in {}\n  → add as=\"<variable>\" to name the loop variable\n  → example: <each of=\"posts()\" as=\"post\" key=\"id\">",
                source_file
            )
        })?;

        let key_strategy = match &source {
            LoopSource::Range(_, _) => KeyStrategy::Index,
            _ => match attrs.get("key") {
                Some(v) if !v.trim().is_empty() => KeyStrategy::Keyed {
                    field_name: v.trim().to_string(),
                },
                _ => {
                    let line = line_number_at(html, span.open_start);
                    warn(&format!(
                        "<each> block missing `key` in {} line {}\n  → using index-based keys (position identity)\n  → limitation: item reordering is not stable with index keys",
                        source_file, line
                    ));
                    KeyStrategy::Index
                }
            },
        };

        let wrapper_attrs = filter_non_directive_attrs(&attrs, &["of", "as", "key", "data-each"]);
        let wrapper_attrs_html = serialize_attrs_to_html(&wrapper_attrs);

        let template_raw = html[span.open_end..span.close_start].to_string();

        // Warn when single-brace expressions are found — likely `{expr}` instead of `{{expr}}`.
        for expr in find_single_brace_bindings(&template_raw) {
            warn(&format!(
                "<each> template in {} uses single braces {{{}}}\n  → use double braces {{{{{}}}}} to bind a value, or remove it if it's not a binding",
                source_file, expr, expr
            ));
        }

        ensure_components_registered(&template_raw, component_registry, source_file)?;
        let expanded_template =
            expand_component_tags(&template_raw, component_registry).with_context(|| {
                format!(
                    "failed to expand <each> template components in {}\n  → inspect component tags inside the loop body",
                    source_file
                )
            })?;

        let root_count = count_root_elements(&expanded_template);
        if root_count > 1 {
            let key_hint = match &key_strategy {
                KeyStrategy::Keyed { field_name } => field_name.clone(),
                KeyStrategy::Index => "index".to_string(),
            };
            bail!(
                "error: <each> block in {} has {} root elements\n  \
                 → wrap them in a single container element\n  \
                 → example:\n    \
                 <each of=\"{}\" as=\"{}\" key=\"{}\">\n      \
                 <div class=\"...\">\n        \
                 <!-- your elements here -->\n      \
                 </div>\n    \
                 </each>",
                source_file,
                root_count,
                of_attr,
                item_var,
                key_hint
            );
        }

        let extraction = extract_template_bindings(&expanded_template, &item_var);

        // Warn when the same field is bound on multiple elements — only the first will update.
        for field in &extraction.duplicate_fields {
            let binding = format!("{{{{{}.{}}}}}", item_var, field);
            warn(&format!(
                "<each> template in {}: {} appears on multiple elements — only the first element will be updated\n  → move the binding to a single element or restructure the template",
                source_file, binding
            ));
        }

        let fx_index_by_node = build_fx_index_map(&extraction.targets);
        let template_html = inject_fx_markers(&expanded_template, &fx_index_by_node);
        let bindings = to_template_bindings(&extraction.targets, &fx_index_by_node);

        let id = site_id(scope_name, "each", index);
        out.push_str(&format!(
            "<div data-each=\"{}\"{}></div>",
            id, wrapper_attrs_html
        ));

        let dynamic_component_names = collect_dynamic_names(&template_html);
        sites.push(EachSite {
            id,
            source,
            item_var,
            key_strategy,
            dynamic_component_names,
            template_html,
            bindings,
        });

        index += 1;
        cursor = span.close_end;
    }

    out.push_str(&html[cursor..]);
    Ok((out, sites))
}

#[derive(Debug, Clone)]
pub(crate) struct TagSpan {
    pub(crate) open_start: usize,
    pub(crate) open_end: usize,
    pub(crate) close_start: usize,
    pub(crate) close_end: usize,
    pub(crate) open_tag: String,
}

/// Find the byte offset of a `<tag_name` open tag, requiring a proper word
/// boundary after the name so that `"if"` never matches `"iframe"`.
fn find_tag_open(html: &str, tag_name: &str, from: usize) -> Option<usize> {
    let pat = format!("<{}", tag_name);
    let mut search = from;
    loop {
        let rel = html[search..].find(&pat)?;
        let pos = search + rel;
        let after = pos + pat.len();
        match html.as_bytes().get(after) {
            // Valid boundary: whitespace, '>', or '/' (self-closing or end of tag).
            None | Some(b' ') | Some(b'\t') | Some(b'\n') | Some(b'\r') | Some(b'>')
            | Some(b'/') => {
                return Some(pos);
            }
            _ => {
                search = after;
            }
        }
    }
}

pub(crate) fn find_tag_span(html: &str, tag_name: &str, from: usize) -> Option<TagSpan> {
    let open_pat = format!("<{}", tag_name);
    let close_pat = format!("</{}>", tag_name);
    let open_start = find_tag_open(html, tag_name, from)?;
    let open_end = open_start + html[open_start..].find('>')? + 1;
    let mut depth = 1usize;
    let mut pos = open_end;

    while pos < html.len() {
        let next_open = find_tag_open(html, tag_name, pos);
        let next_close = html[pos..].find(&close_pat).map(|v| pos + v);
        let close_start = next_close?;

        if let Some(open_nested) = next_open
            && open_nested < close_start
        {
            depth += 1;
            pos = open_nested + open_pat.len();
            continue;
        }

        depth = depth.saturating_sub(1);
        let close_end = close_start + close_pat.len();
        if depth == 0 {
            return Some(TagSpan {
                open_start,
                open_end,
                close_start,
                close_end,
                open_tag: html[open_start..open_end].to_string(),
            });
        }
        pos = close_end;
    }

    None
}

fn ensure_components_registered(
    html: &str,
    component_registry: &HashMap<String, CompiledComponent>,
    page_path: &str,
) -> Result<()> {
    for component_name in collect_component_references(html) {
        if !component_registry.contains_key(&component_name) {
            bail!(
                "<each> block references component '{}' which is not registered\n  in {}\n  → ensure src/components/{0}/{0}.html exists",
                component_name,
                page_path
            );
        }
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct BindingTarget {
    field: String,
    node_index: usize,
    kind: BindingKind,
    attr_template: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct BindingExtraction {
    targets: Vec<BindingTarget>,
    /// Fields that appeared on more than one element; only the first is bound.
    duplicate_fields: Vec<String>,
}

// Count top-level root elements in an HTML fragment.
fn count_root_elements(html: &str) -> usize {
    let mut index = 0usize;
    let mut depth = 0i32;
    let mut roots = 0usize;

    while index < html.len() {
        let Some(tag_rel) = html[index..].find('<') else {
            break;
        };
        let tag_start = index + tag_rel;
        let Some(tag_end_rel) = html[tag_start..].find('>') else {
            break;
        };
        let tag_end = tag_start + tag_end_rel;
        let raw_tag = html[tag_start + 1..tag_end].trim();

        if raw_tag.starts_with("!--") {
            index = tag_end + 1;
            continue;
        }

        if raw_tag.starts_with('!') || raw_tag.starts_with('?') {
            index = tag_end + 1;
            continue;
        }

        if raw_tag.starts_with('/') {
            if depth > 0 {
                depth -= 1;
            }
            index = tag_end + 1;
            continue;
        }

        let tag_name = raw_tag
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .trim_end_matches('/');
        let lower = tag_name.to_ascii_lowercase();
        let self_closing = raw_tag.ends_with('/') || is_void_element(&lower);

        if depth == 0 {
            roots += 1;
        }

        if !self_closing {
            depth += 1;
        }

        index = tag_end + 1;
    }

    roots
}

/// One `<each>` template binding field, with the escape mode it was written in.
struct BindingField {
    /// Field name on the loop item, e.g. `content` from `{{message.content}}`.
    name: String,
    /// True when written with triple braces (`{{{...}}}`), meaning raw HTML.
    raw: bool,
}

// Extract first-seen template bindings from expanded loop HTML.
fn extract_template_bindings(template_html: &str, item_var: &str) -> BindingExtraction {
    let mut targets = Vec::new();
    let mut seen_fields = HashSet::<String>::new();
    let mut duplicates = Vec::<String>::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut cursor = 0usize;
    let mut node_index = 0usize;

    while cursor < template_html.len() {
        let Some(next_tag_rel) = template_html[cursor..].find('<') else {
            let text = &template_html[cursor..];
            if let Some(current_node_index) = stack.last().copied() {
                collect_text_bindings(
                    text,
                    item_var,
                    current_node_index,
                    &mut seen_fields,
                    &mut targets,
                    &mut duplicates,
                );
            }
            break;
        };

        let next_tag = cursor + next_tag_rel;
        let text = &template_html[cursor..next_tag];
        if let Some(current_node_index) = stack.last().copied() {
            collect_text_bindings(
                text,
                item_var,
                current_node_index,
                &mut seen_fields,
                &mut targets,
                &mut duplicates,
            );
        }

        let Some(tag_end_rel) = template_html[next_tag..].find('>') else {
            break;
        };
        let tag_end = next_tag + tag_end_rel;
        let tag_src = template_html[next_tag + 1..tag_end].trim();

        if tag_src.starts_with("!--") || tag_src.starts_with('!') || tag_src.starts_with('?') {
            cursor = tag_end + 1;
            continue;
        }

        if tag_src.starts_with('/') {
            stack.pop();
            cursor = tag_end + 1;
            continue;
        }

        let self_closing = tag_src.ends_with('/');
        let open_src = if self_closing {
            tag_src[..tag_src.len().saturating_sub(1)].trim_end()
        } else {
            tag_src
        };

        let mut parts = open_src.splitn(2, char::is_whitespace);
        let tag = parts.next().unwrap_or_default().trim().to_ascii_lowercase();
        if tag.is_empty() {
            cursor = tag_end + 1;
            continue;
        }

        let attrs_src = parts.next().unwrap_or_default();
        let current_node_index = node_index;
        node_index += 1;

        for (attr_name, attr_value) in parse_attrs_ordered_payload(attrs_src) {
            let attr_name = attr_name.as_str();
            let attr_value = attr_value.as_str();

            for field in extract_binding_fields(attr_value, item_var) {
                collect_binding_target(
                    &field.name,
                    current_node_index,
                    BindingKind::Attribute(attr_name.to_string()),
                    Some(attr_value.to_string()),
                    &mut seen_fields,
                    &mut targets,
                    &mut duplicates,
                );
            }
        }

        let is_void = is_void_element(&tag);
        if !self_closing && !is_void {
            stack.push(current_node_index);
        }

        cursor = tag_end + 1;
    }

    BindingExtraction {
        targets,
        duplicate_fields: duplicates,
    }
}

fn collect_text_bindings(
    text: &str,
    item_var: &str,
    node_index: usize,
    seen_fields: &mut HashSet<String>,
    out: &mut Vec<BindingTarget>,
    duplicates: &mut Vec<String>,
) {
    for field in extract_binding_fields(text, item_var) {
        let kind = if field.raw {
            BindingKind::Html
        } else {
            BindingKind::Text
        };
        collect_binding_target(
            &field.name,
            node_index,
            kind,
            None,
            seen_fields,
            out,
            duplicates,
        );
    }
}

fn collect_binding_target(
    field: &str,
    node_index: usize,
    kind: BindingKind,
    attr_template: Option<String>,
    seen_fields: &mut HashSet<String>,
    out: &mut Vec<BindingTarget>,
    duplicates: &mut Vec<String>,
) {
    if !seen_fields.insert(field.to_string()) {
        if !duplicates.contains(&field.to_string()) {
            duplicates.push(field.to_string());
        }
        return;
    }

    out.push(BindingTarget {
        field: field.to_string(),
        node_index,
        kind,
        attr_template,
    });
}

fn build_fx_index_map(targets: &[BindingTarget]) -> HashMap<usize, usize> {
    let mut map = HashMap::new();
    let mut next_index = 0usize;

    for target in targets {
        if map.contains_key(&target.node_index) {
            continue;
        }
        map.insert(target.node_index, next_index);
        next_index += 1;
    }

    map
}

fn to_template_bindings(
    targets: &[BindingTarget],
    fx_index_by_node: &HashMap<usize, usize>,
) -> Vec<TemplateBinding> {
    let mut out = Vec::with_capacity(targets.len());
    for target in targets {
        let Some(fx_index) = fx_index_by_node.get(&target.node_index).copied() else {
            continue;
        };

        out.push(TemplateBinding {
            field: target.field.clone(),
            fx_index,
            kind: target.kind.clone(),
            attr_template: target.attr_template.clone(),
        });
    }
    out
}

fn inject_fx_markers(template_html: &str, fx_index_by_node: &HashMap<usize, usize>) -> String {
    if fx_index_by_node.is_empty() {
        return template_html.to_string();
    }

    let mut out = String::with_capacity(template_html.len() + (fx_index_by_node.len() * 14));
    let mut cursor = 0usize;
    let mut node_index = 0usize;

    while cursor < template_html.len() {
        let Some(next_tag_rel) = template_html[cursor..].find('<') else {
            out.push_str(&template_html[cursor..]);
            break;
        };

        let next_tag = cursor + next_tag_rel;
        out.push_str(&template_html[cursor..next_tag]);

        let Some(tag_end_rel) = template_html[next_tag..].find('>') else {
            out.push_str(&template_html[next_tag..]);
            break;
        };

        let tag_end = next_tag + tag_end_rel;
        let raw_tag = &template_html[next_tag..=tag_end];
        let tag_src = template_html[next_tag + 1..tag_end].trim();

        if tag_src.starts_with("!--") || tag_src.starts_with('!') || tag_src.starts_with('?') {
            out.push_str(raw_tag);
            cursor = tag_end + 1;
            continue;
        }

        if tag_src.starts_with('/') {
            out.push_str(raw_tag);
            cursor = tag_end + 1;
            continue;
        }

        let current_node_index = node_index;
        node_index += 1;

        if let Some(fx_index) = fx_index_by_node.get(&current_node_index).copied() {
            out.push_str(&append_data_fx_attr(raw_tag, fx_index));
        } else {
            out.push_str(raw_tag);
        }

        cursor = tag_end + 1;
    }

    out
}

fn append_data_fx_attr(raw_tag: &str, fx_index: usize) -> String {
    if raw_tag.contains("data-fx=") {
        return raw_tag.to_string();
    }

    if raw_tag.ends_with("/>") {
        let insert_at = raw_tag.len().saturating_sub(2);
        return format!(
            "{} data-fx=\"{}\"{}",
            &raw_tag[..insert_at],
            fx_index,
            &raw_tag[insert_at..]
        );
    }

    if raw_tag.ends_with('>') {
        let insert_at = raw_tag.len().saturating_sub(1);
        return format!("{} data-fx=\"{}\">", &raw_tag[..insert_at], fx_index);
    }

    raw_tag.to_string()
}

fn extract_binding_fields(input: &str, item_var: &str) -> Vec<BindingField> {
    let mut out: Vec<BindingField> = Vec::new();
    let mut seen = HashSet::new();

    let mut push = |name: String, raw: bool| {
        if seen.insert(name.clone()) {
            out.push(BindingField { name, raw });
        }
    };

    // Triple braces first, so `{{{x}}}` is not misread as `{{x}}`.
    for cap in triple_mustache_re().captures_iter(input) {
        let raw = cap.get(1).map(|m| m.as_str()).unwrap_or_default();
        if let Some(name) = normalize_field(raw, item_var) {
            push(name, true);
        }
    }

    // Mask triple-brace regions before scanning for double braces.
    let masked = triple_mustache_re().replace_all(input, "\u{0}").to_string();
    for cap in mustache_capture_re().captures_iter(&masked) {
        let raw = cap.get(1).map(|m| m.as_str()).unwrap_or_default();
        if let Some(name) = normalize_field(raw, item_var) {
            push(name, false);
        }
    }

    out
}

/// Resolve a binding expression to a field name on the loop item.
///
/// Accepts `field` and `item.field`; rejects nested paths and non-identifiers.
fn normalize_field(raw: &str, item_var: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }

    if let Some(rest) = raw.strip_prefix(&format!("{}.", item_var)) {
        if rest.contains('.') || rest.is_empty() {
            return None;
        }
        return Some(rest.to_string());
    }

    if raw.contains('.') || !is_identifier(raw) {
        return None;
    }

    Some(raw.to_string())
}

fn is_identifier(input: &str) -> bool {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn is_void_element(tag_name: &str) -> bool {
    matches!(
        tag_name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

/// Regex matching single-brace expressions like `{word}` or `{word.field}`.
/// Used to detect mistaken `{expr}` where `{{expr}}` was intended.
fn single_brace_re() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"\{([A-Za-z_][^{}]*)\}").unwrap())
}

/// Find single-brace expressions in HTML that were likely meant as `{{bindings}}`.
///
/// Masks `{{...}}` double-brace patterns first so they don't match as single braces.
fn find_single_brace_bindings(html: &str) -> Vec<String> {
    // Mask legitimate bindings first so they don't produce false positives.
    // Triple braces are masked before double braces so `{{{x}}}` is not
    // reported as a single-brace expression.
    let masked = triple_mustache_re().replace_all(html, "\x00masked\x00");
    let masked = mustache_capture_re().replace_all(&masked, "\x00masked\x00");
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    for cap in single_brace_re().captures_iter(&masked) {
        let expr = cap.get(1).map(|m| m.as_str().trim()).unwrap_or_default();
        if !expr.is_empty() && seen.insert(expr.to_string()) {
            found.push(expr.to_string());
        }
    }
    found
}

fn parse_attrs(open_tag: &str) -> Result<HashMap<String, String>> {
    let mut input = open_tag
        .trim()
        .trim_start_matches("<each")
        .trim_end_matches('>');
    if input.ends_with('/') {
        input = input[..input.len().saturating_sub(1)].trim_end();
    }
    Ok(parse_attrs_payload(input))
}

fn line_number_at(source: &str, byte_index: usize) -> usize {
    source[..byte_index].bytes().filter(|b| *b == b'\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry(dynamic: bool) -> HashMap<String, CompiledComponent> {
        let mut map = HashMap::new();
        map.insert(
            "PostCard".to_string(),
            CompiledComponent {
                name: "PostCard".to_string(),
                path: "src/components/PostCard/PostCard.html".into(),
                html: if dynamic {
                    "<article tinyfx-dynamic data-component=\"PostCard\" data-title=\"{{title}}\"></article>"
                        .to_string()
                } else {
                    "<article data-title=\"{{title}}\"></article>".to_string()
                },
                is_dynamic: dynamic,
                each_sites: Vec::new(),
                if_sites: Vec::new(),
            },
        );
        map
    }

    #[test]
    fn parse_simple_each_block() {
        let html = "<each of=\"posts()\" as=\"post\" key=\"id\"><div>{{post.title}}</div></each>";
        let (out, sites) =
            parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
                .expect("should parse each");
        assert!(out.contains("data-each=\"index_each_0\""));
        assert_eq!(sites.len(), 1);
    }

    #[test]
    fn parse_each_keyless_plain_array() {
        let html = "<each of=\"items\" as=\"item\"><div>{{item}}</div></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("should parse keyless plain array");
        assert!(matches!(sites[0].source, LoopSource::Plain(_)));
        assert!(matches!(sites[0].key_strategy, KeyStrategy::Index));
    }

    #[test]
    fn parse_each_keyless_signal() {
        let html = "<each of=\"items()\" as=\"item\"><div>{{item}}</div></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("should parse keyless signal");
        assert!(matches!(sites[0].source, LoopSource::Signal(_)));
        assert!(matches!(sites[0].key_strategy, KeyStrategy::Index));
    }

    #[test]
    fn parse_each_keyed_field() {
        let html = "<each of=\"posts\" as=\"post\" key=\"id\"><div>{{post.title}}</div></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("should parse keyed field");
        assert_eq!(
            sites[0].key_strategy,
            KeyStrategy::Keyed {
                field_name: "id".to_string()
            }
        );
    }

    #[test]
    fn parse_each_extracts_text_bindings_with_fx_index() {
        let html = "<each of=\"posts\" as=\"post\" key=\"id\"><p>{{post.title}}</p></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("should parse text binding");
        assert_eq!(sites[0].bindings.len(), 1);
        assert_eq!(sites[0].bindings[0].field, "title");
        assert_eq!(sites[0].bindings[0].kind, BindingKind::Text);
        assert_eq!(sites[0].bindings[0].fx_index, 0);
        assert!(sites[0].template_html.contains("data-fx=\"0\""));
    }

    #[test]
    fn parse_each_triple_braces_bind_as_html() {
        let html = "<each of=\"posts\" as=\"post\" key=\"id\"><p>{{{post.body}}}</p></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("should parse raw html binding");
        assert_eq!(sites[0].bindings.len(), 1);
        assert_eq!(sites[0].bindings[0].field, "body");
        assert_eq!(sites[0].bindings[0].kind, BindingKind::Html);
    }

    #[test]
    fn parse_each_double_braces_bind_as_escaped_text() {
        let html = "<each of=\"posts\" as=\"post\" key=\"id\"><p>{{post.body}}</p></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("should parse text binding");
        assert_eq!(sites[0].bindings[0].kind, BindingKind::Text);
    }

    #[test]
    fn parse_each_extracts_attr_bindings() {
        let html = "<each of=\"posts\" as=\"post\" key=\"id\"><img src=\"{{post.url}}\"></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("should parse attr binding");
        assert_eq!(sites[0].bindings.len(), 1);
        assert_eq!(sites[0].bindings[0].field, "url");
        assert_eq!(
            sites[0].bindings[0].kind,
            BindingKind::Attribute("src".to_string())
        );
        assert_eq!(sites[0].bindings[0].fx_index, 0);
        assert_eq!(
            sites[0].bindings[0].attr_template.as_deref(),
            Some("{{post.url}}")
        );
    }

    #[test]
    fn parse_each_extracts_attr_template_with_static_and_dynamic_parts() {
        let html = "<each of=\"posts\" as=\"post\" key=\"id\"><div class=\"message {{post.own}}\"></div></each>";
        let (_, sites) = parse_each_blocks(
            html,
            "chat",
            "src/components/Chat/Chat.html",
            &registry(false),
        )
        .expect("should parse mixed class binding");

        assert_eq!(sites[0].bindings.len(), 1);
        assert_eq!(sites[0].bindings[0].field, "own");
        assert_eq!(sites[0].bindings[0].fx_index, 0);
        assert_eq!(
            sites[0].bindings[0].attr_template.as_deref(),
            Some("message {{post.own}}")
        );
    }

    #[test]
    fn parse_each_range_is_always_index_keyed() {
        let numeric = "<each of=\"10\" as=\"i\" key=\"id\"><span>{{i}}</span></each>";
        let explicit = "<each of=\"1..5\" as=\"i\" key=\"id\"><span>{{i}}</span></each>";

        let (_, numeric_sites) =
            parse_each_blocks(numeric, "index", "src/pages/index.html", &registry(false))
                .expect("numeric range should parse");
        let (_, explicit_sites) =
            parse_each_blocks(explicit, "index", "src/pages/index.html", &registry(false))
                .expect("explicit range should parse");

        assert!(matches!(numeric_sites[0].source, LoopSource::Range(0, 10)));
        assert!(matches!(explicit_sites[0].source, LoopSource::Range(1, 5)));
        assert!(matches!(numeric_sites[0].key_strategy, KeyStrategy::Index));
        assert!(matches!(explicit_sites[0].key_strategy, KeyStrategy::Index));
    }

    #[test]
    fn parse_each_single_root_passes() {
        let html = "<each of=\"items\" as=\"item\"><div><span>{{item}}</span></div></each>";
        parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("single-root each should pass");
    }

    #[test]
    fn parse_each_multiple_roots_errors() {
        let html = "<each of=\"items\" as=\"item\"><div></div><p></p></each>";
        let err = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect_err("multiple roots should error");
        assert!(err.to_string().contains("has 2 root elements"));
    }

    #[test]
    fn parse_each_multiple_roots_error_contains_source_file() {
        let html = "<each of=\"items\" as=\"item\"><div></div><p></p></each>";
        let err = parse_each_blocks(
            html,
            "chat",
            "src/components/Chat/Chat.html",
            &registry(false),
        )
        .expect_err("multiple roots should error");
        assert!(err.to_string().contains("src/components/Chat/Chat.html"));
    }

    #[test]
    fn parse_each_multiple_roots_error_contains_of_attr() {
        let html = "<each of=\"messages()\" as=\"message\"><div></div><p></p></each>";
        let err = parse_each_blocks(
            html,
            "chat",
            "src/components/Chat/Chat.html",
            &registry(false),
        )
        .expect_err("multiple roots should error");
        assert!(
            err.to_string()
                .contains("<each of=\"messages()\" as=\"message\" key=\"index\">")
        );
    }

    #[test]
    fn parse_each_binding_index_not_duplicated() {
        let html = "<each of=\"messages()\" as=\"message\" key=\"id\"><div class=\"message\"><span class=\"user\">{{message.username}}</span></div></each>";
        let (_, sites) = parse_each_blocks(
            html,
            "chat",
            "src/components/Chat/Chat.html",
            &registry(false),
        )
        .expect("should parse nested text binding index");

        assert_eq!(sites[0].bindings.len(), 1);
        assert_eq!(sites[0].bindings[0].field, "username");
        assert_eq!(sites[0].bindings[0].fx_index, 0);
        assert!(
            sites[0]
                .template_html
                .contains("<span class=\"user\" data-fx=\"0\">")
        );
    }

    #[test]
    fn parse_each_root_binding_gets_data_fx() {
        let html = "<each of=\"items\" as=\"item\" key=\"id\"><div class=\"row {{item.kind}}\"></div></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("root binding should parse");

        assert_eq!(sites[0].bindings.len(), 1);
        assert_eq!(sites[0].bindings[0].fx_index, 0);
        assert!(
            sites[0]
                .template_html
                .contains("<div class=\"row {{item.kind}}\" data-fx=\"0\"></div>")
        );
    }

    #[test]
    fn parse_each_multiple_bindings_share_same_fx_marker_when_same_element() {
        let html = "<each of=\"items\" as=\"item\" key=\"id\"><img src=\"{{item.src}}\" alt=\"{{item.alt}}\"></each>";
        let (_, sites) = parse_each_blocks(html, "index", "src/pages/index.html", &registry(false))
            .expect("multiple attrs should parse");

        assert_eq!(sites[0].bindings.len(), 2);
        assert_eq!(sites[0].bindings[0].fx_index, sites[0].bindings[1].fx_index);
        assert!(sites[0].template_html.contains("data-fx=\"0\""));
    }
}
