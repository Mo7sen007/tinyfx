//! # serve::watcher
//!
//! File watcher for the TinyFX development server.
//!
//! ## Responsibilities
//! - Watch the source tree for meaningful changes
//! - Ignore generated files that would trigger rebuild loops
//! - Trigger rebuilds and browser reload notifications
//!
//! ## What this module does NOT do
//! - It does not serve HTTP responses
//! - It does not handle WebSocket connections
//! - It does not contain build phase logic

use std::path::PathBuf;
use std::time::Duration;

use crate::build;
use crate::config;
use anyhow::Result;
use notify::{Event, RecursiveMode, Watcher, recommended_watcher};
use tokio::sync::broadcast;

/// Normalise a path for comparison.
///
/// Windows exposes the same file as `\\?\C:\dir\file` (from `canonicalize`) and
/// `C:\dir\file` (from directory-change notifications). Strip the verbatim
/// prefix and fold case so both spellings compare equal.
fn normalize_path(path: &std::path::Path) -> PathBuf {
    #[cfg(windows)]
    {
        let raw = path.to_string_lossy();
        let stripped = match raw.strip_prefix(r"\\?\") {
            // `\\?\UNC\server\share` is the verbatim form of `\\server\share`.
            Some(rest) => match rest.strip_prefix(r"UNC\") {
                Some(unc) => format!(r"\\{}", unc),
                None => rest.to_string(),
            },
            None => raw.to_string(),
        };
        return PathBuf::from(stripped.to_lowercase());
    }

    #[cfg(not(windows))]
    {
        path.to_path_buf()
    }
}

/// Watch the TinyFX source tree for file-system changes.
///
/// On first change a 100 ms debounce window is opened to coalesce rapid
/// bursts such as formatters or generator output. After the burst settles,
/// the current project is rebuilt and a reload signal is broadcast to all
/// connected WebSocket clients.
///
/// # Errors
/// Returns an error when the watch root cannot be resolved, when the notify
/// watcher cannot be created, or when a triggered rebuild fails.
pub async fn watch(config: &config::Config, tx: broadcast::Sender<()>) -> Result<()> {
    let (notify_tx, mut notify_rx) = tokio::sync::mpsc::channel::<()>(32);

    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    let src_dir = PathBuf::from(config.entry.trim_end_matches('/'));
    let watch_dir = std::fs::canonicalize(&src_dir).unwrap_or_else(|_| cwd.join(&src_dir));

    // Build absolute ignore paths so they match what notify actually emits.
    //
    // 1. The generated glue file lives inside src/ but must not retrigger builds.
    let gen_file = watch_dir.join("tinyfx.gen.ts");

    // 2. The output directory (dist/) is outside src/ but the build also
    //    touches files there; resolve it absolutely to be sure.
    let out_dir =
        std::fs::canonicalize(&config.out_dir).unwrap_or_else(|_| cwd.join(&config.out_dir));

    // Windows reports paths in several spellings (`\\?\C:\...` from
    // `canonicalize`, `C:\...` from some backends). Compare on a normalised
    // form so the ignore rules match regardless of which form arrives.
    let gen_file_norm = normalize_path(&gen_file);
    let out_dir_norm = normalize_path(&out_dir);

    let mut watcher = recommended_watcher(move |res: notify::Result<Event>| {
        if let Ok(ev) = res {
            // Ignore events that are just Access (Reads) to avoid unnecessary triggers
            if ev.kind.is_access() {
                return;
            }

            let mut ignore = false;
            for p in &ev.paths {
                let p_norm = normalize_path(p);
                if p_norm == gen_file_norm {
                    ignore = true;
                    break;
                }
                if p_norm.starts_with(&out_dir_norm) {
                    ignore = true;
                    break;
                }
            }

            if !ignore {
                let _ = notify_tx.blocking_send(());
            }
        }
    })?;

    watcher.watch(watch_dir.as_path(), RecursiveMode::Recursive)?;
    println!("[tinyfx] Watching {:?} for changes ...", watch_dir);

    while notify_rx.recv().await.is_some() {
        // Debounce: wait 100 ms then drain any further events in the queue.
        tokio::time::sleep(Duration::from_millis(100)).await;
        while notify_rx.try_recv().is_ok() {}

        println!("[tinyfx] Change detected — reloading browsers ...");
        build::run_build(config)?;
        let _ = tx.send(());
    }

    Ok(())
}
