#!/usr/bin/env bash
# Package the Snapfit app and panel applet as a .deb that installs system-wide.
#
# Usage: packaging/build-snapfit-deb.sh   (prints the path of the .deb)
set -euo pipefail

app="$(cd "$(dirname "$0")/.." && pwd)"
cd "$app"
cargo build --release >&2

id="io.github.eduardafa.Snapfit"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
arch="$(dpkg --print-architecture)"
stage="$app/target/deb/snapfit_${version}_${arch}"
icons="$stage/usr/share/icons/hicolor/scalable/apps"

rm -rf "$app/target/deb"
install -Dm0755 target/release/snapfit "$stage/usr/bin/snapfit"
install -Dm0755 target/release/snapfit-applet "$stage/usr/bin/snapfit-applet"
install -Dm0644 "resources/$id.desktop" "$stage/usr/share/applications/$id.desktop"
install -Dm0644 "resources/${id}Applet.desktop" "$stage/usr/share/applications/${id}Applet.desktop"
install -Dm0644 "resources/icons/hicolor/scalable/apps/$id.svg" "$icons/$id.svg"
install -Dm0644 "resources/icons/hicolor/scalable/apps/$id-symbolic.svg" "$icons/$id-symbolic.svg"
install -Dm0644 LICENSE "$stage/usr/share/doc/snapfit/copyright"

# Shared libraries the binaries link to, as package dependencies.
work="$(mktemp -d)"
mkdir -p "$work/debian"
printf 'Source: snapfit\n\nPackage: snapfit\nArchitecture: %s\n' "$arch" > "$work/debian/control"
shlibs="$(cd "$work" && dpkg-shlibdeps -O "$stage/usr/bin/snapfit" "$stage/usr/bin/snapfit-applet" 2>/dev/null \
    | sed -n 's/^shlibs:Depends=//p')"
rm -rf "$work"

mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: snapfit
Version: ${version}
Architecture: ${arch}
Maintainer: Eduarda França <54603419+eduardafa@users.noreply.github.com>
Depends: ${shlibs}, libwayland-client0
Recommends: cosmic-comp
Section: x11
Priority: optional
Homepage: https://github.com/eduardafa/snapfit
Description: Rectangle-style window snapping for COSMIC
 Settings window and panel applet for Snapfit: choose keyboard shortcuts for
 snapping windows to halves, thirds, corners and more, set what each screen
 edge does when dragging a window, and adjust gaps and other options.
 .
 Needs the Snapfit build of cosmic-comp, which does the snapping.
CONTROL

dpkg-deb --root-owner-group --build "$stage" >&2
echo "$stage.deb"
