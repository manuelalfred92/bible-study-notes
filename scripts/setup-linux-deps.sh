#!/usr/bin/env bash
# Richtet die Linux-Build-Voraussetzungen ein, ohne sudo auszukommen.
#
# Bevorzugter Weg (mit sudo): Systempakete installieren.
#   dnf install webkit2gtk4.1-devel libsoup3-devel javascriptcoregtk4.1-devel librsvg2-devel
#
# Fallback ohne sudo: RPMs in ein lokales Sysroot entpacken und
# src-tauri/.cargo/config.toml mit PKG_CONFIG_PATH darauf zeigen lassen.
set -euo pipefail

TOOLCHAIN_DIR="${HOME}/.local/share/bible-study-notes/toolchain"
SYSROOT="${TOOLCHAIN_DIR}/sysroot"

if pkg-config --exists webkit2gtk-4.1 2>/dev/null; then
  echo "webkit2gtk-4.1 bereits verfügbar: $(pkg-config --modversion webkit2gtk-4.1)"
  exit 0
fi

echo "webkit2gtk-4.1 nicht gefunden. Baue lokales Sysroot unter ${SYSROOT} …"
mkdir -p "${SYSROOT}"
WORKDIR="$(mktemp -d)"
trap 'rm -rf "${WORKDIR}"' EXIT

# RPMs besorgen (dnf download oder dnf reposync-Alternative).
if command -v dnf-download >/dev/null 2>&1 || dnf download --help >/dev/null 2>&1; then
  (cd "${WORKDIR}" && dnf download \
    webkit2gtk4.1-devel libsoup3-devel javascriptcoregtk4.1-devel \
    librsvg2-devel sqlite-devel libpsl-devel krb5-devel libnghttp2-devel \
    glib2-devel gobject-introspection-devel cairo-devel pango-devel \
    gdk-pixbuf2-devel gtk3-devel openssl-devel >/dev/null 2>&1) || {
    echo "dnf download fehlgeschlagen. Bitte Systempakete mit sudo installieren:"
    echo "  dnf install webkit2gtk4.1-devel libsoup3-devel javascriptcoregtk4.1-devel librsvg2-devel"
    exit 1
  }
else
  echo "dnf download nicht verfügbar. Bitte Systempakete mit sudo installieren:"
  echo "  dnf install webkit2gtk4.1-devel libsoup3-devel javascriptcoregtk4.1-devel librsvg2-devel"
  exit 1
fi

# Entpacken (nur /usr-Teil).
for rpm in "${WORKDIR}"/*.rpm; do
  rpm2cpio "${rpm}" | (cd "${SYSROOT}" && cpio -idmu --quiet './usr/*' 2>/dev/null) || true
done

# .pc-Dateien auf das Sysroot umleiten.
if [ -d "${SYSROOT}/usr/lib64/pkgconfig" ]; then
  sed -i "s|^prefix=.*|prefix=${SYSROOT}/usr|; s|^exec_prefix=.*|exec_prefix=\${prefix}|; s|^libdir=.*|libdir=\${exec_prefix}/lib64|" \
    "${SYSROOT}"/usr/lib64/pkgconfig/*.pc 2>/dev/null || true
fi

# Defekte .so-Symlinks auf absolute Systempfade zeigen lassen.
find "${SYSROOT}/usr/lib64" -xtype l | while read -r link; do
  target="$(readlink "${link}")"
  base="$(basename "${target}")"
  if [ -e "/usr/lib64/${base}" ]; then
    ln -sf "/usr/lib64/${base}" "${link}"
  fi
done

CARGO_CFG="${PWD}/src-tauri/.cargo/config.toml"
mkdir -p "$(dirname "${CARGO_CFG}")"
cat > "${CARGO_CFG}" <<EOF
# Maschinenlokal (nicht committen): lokales WebKit-Sysroot.
[env]
PKG_CONFIG_PATH = "${SYSROOT}/usr/lib64/pkgconfig"
EOF

export PKG_CONFIG_PATH="${SYSROOT}/usr/lib64/pkgconfig"
if pkg-config --exists webkit2gtk-4.1; then
  echo "Sysroot bereit: webkit2gtk-4.1 $(pkg-config --modversion webkit2gtk-4.1)"
  echo "src-tauri/.cargo/config.toml geschrieben."
else
  echo "Sysroot unvollständig — bitte Systempakete mit sudo installieren."
  exit 1
fi
