#!/usr/bin/env bash
# Package the patched cosmic-comp (sibling checkout) as a .deb that replaces
# Pop!_OS's cosmic-comp package. Contents and dependencies match the stock
# package; only the compositor binary differs.
#
# Usage: packaging/build-cosmic-comp-deb.sh   (prints the path of the .deb)
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
comp="$(cd "$here/../../cosmic-comp" && pwd)"
cd "$comp"

cargo build --release >&2

commit="$(git rev-parse --short HEAD)"
version="0.1~$(date +%s)~cosmicsnap~${commit}"
arch="$(dpkg --print-architecture)"
stage="$comp/target/deb/cosmic-comp_${version}_${arch}"

rm -rf "$comp/target/deb"
install -Dm0755 target/release/cosmic-comp "$stage/usr/bin/cosmic-comp"
install -Dm0644 data/keybindings.ron \
    "$stage/usr/share/cosmic/com.system76.CosmicSettings.Shortcuts/v1/defaults"
install -Dm0644 data/tiling-exceptions.ron \
    "$stage/usr/share/cosmic/com.system76.CosmicSettings.WindowRules/v1/tiling_exception_defaults"
install -Dm0644 debian/copyright "$stage/usr/share/doc/cosmic-comp/copyright"

mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: cosmic-comp
Version: ${version}
Architecture: ${arch}
Maintainer: Eduarda França <54603419+eduardafa@users.noreply.github.com>
Depends: libc6 (>= 2.39), libdisplay-info1 (>= 0.1.1), libgbm1 (>= 21.3.0~rc1), libgcc-s1 (>= 4.2), libinput10 (>= 1.19.1), libpixman-1-0 (>= 0.30.0), libseat1 (>= 0.5.0), libudev1 (>= 183), libxkbcommon0 (>= 0.5.0), libegl1, libwayland-server0
Recommends: cosmic-session, libgl1-mesa-dri
Section: x11
Priority: optional
Homepage: https://github.com/eduardafa/cosmic-snap
Description: COSMIC compositor with Rectangle-style snapping (cosmic-snap)
 cosmic-comp built from the rectangle-snapping branch of
 github.com/eduardafa/cosmic-comp (commit ${commit}). Adds the SnapWindow
 shortcut action: halves, quarters, thirds, two thirds and center.
CONTROL

dpkg-deb --root-owner-group --build "$stage" >&2
echo "$stage.deb"
