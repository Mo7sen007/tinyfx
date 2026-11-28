#!/bin/sh
# TinyFX installer for Linux and macOS.
#
#   curl -fsSL https://github.com/Mo7sen007/tinyfx/releases/latest/download/install.sh | sh
#
# Environment variables:
#   TINYFX_INSTALL_DIR   install destination (default: ~/.local/bin)
#   TINYFX_VERSION       release tag to install (default: latest)

set -eu

REPO="Mo7sen007/tinyfx"
BIN="tinyfx"
INSTALL_DIR="${TINYFX_INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${TINYFX_VERSION:-latest}"

info() { printf '%s\n' "$*"; }
fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

need() {
  command -v "$1" >/dev/null 2>&1 || fail "required command not found: $1"
}

need uname
need tar
if command -v curl >/dev/null 2>&1; then
  fetch() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
  fetch() { wget -qO "$2" "$1"; }
else
  fail "either curl or wget is required"
fi

os="$(uname -s)"
case "$os" in
  Linux)  target_os="unknown-linux-gnu" ;;
  Darwin) target_os="apple-darwin" ;;
  *) fail "unsupported operating system: $os (use install.ps1 on Windows)" ;;
esac

arch="$(uname -m)"
case "$arch" in
  x86_64|amd64)  target_arch="x86_64" ;;
  arm64|aarch64) target_arch="aarch64" ;;
  *) fail "unsupported architecture: $arch" ;;
esac

target="${target_arch}-${target_os}"
archive="${BIN}-${target}.tar.gz"

if [ "$VERSION" = "latest" ]; then
  base="https://github.com/${REPO}/releases/latest/download"
else
  base="https://github.com/${REPO}/releases/download/${VERSION}"
fi

info "Installing ${BIN} (${target}) ..."

tmp="$(mktemp -d)"
# shellcheck disable=SC2064
trap "rm -rf '$tmp'" EXIT INT TERM

fetch "${base}/${archive}" "${tmp}/${archive}" \
  || fail "failed to download ${base}/${archive} — no prebuilt binary for ${target}?"

# Verify the checksum when the release publishes one.
if fetch "${base}/checksums.txt" "${tmp}/checksums.txt" 2>/dev/null; then
  if command -v sha256sum >/dev/null 2>&1; then
    sum_cmd="sha256sum"
  elif command -v shasum >/dev/null 2>&1; then
    sum_cmd="shasum -a 256"
  else
    sum_cmd=""
  fi

  if [ -n "$sum_cmd" ]; then
    expected="$(grep " ${archive}\$" "${tmp}/checksums.txt" | awk '{print $1}')"
    if [ -n "$expected" ]; then
      actual="$($sum_cmd "${tmp}/${archive}" | awk '{print $1}')"
      [ "$expected" = "$actual" ] \
        || fail "checksum mismatch for ${archive} (expected ${expected}, got ${actual})"
      info "  ✓ checksum verified"
    fi
  fi
fi

tar -xzf "${tmp}/${archive}" -C "$tmp" || fail "failed to extract ${archive}"

mkdir -p "$INSTALL_DIR"
if [ -f "${tmp}/${BIN}" ]; then
  mv "${tmp}/${BIN}" "${INSTALL_DIR}/${BIN}"
else
  found="$(find "$tmp" -type f -name "$BIN" -perm -u+x | head -n 1)"
  [ -n "$found" ] || fail "could not find the ${BIN} binary in ${archive}"
  mv "$found" "${INSTALL_DIR}/${BIN}"
fi
chmod +x "${INSTALL_DIR}/${BIN}"

info "  ✓ installed to ${INSTALL_DIR}/${BIN}"

case ":${PATH}:" in
  *":${INSTALL_DIR}:"*)
    ;;
  *)
    info ""
    info "Add this directory to your PATH:"
    info "  export PATH=\"${INSTALL_DIR}:\$PATH\""
    ;;
esac

info ""
info "Done. Verify with: ${BIN} --version"
