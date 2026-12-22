#!/usr/bin/env bash
# Construit dist/AtlasPCMonitor-<version>-x86_64.AppImage : Atlas PC Monitor en visionneuse de rapports.
#
#   sudo apt install squashfs-tools patchelf curl gawk pkg-config libfontconfig-dev
#   pip install ziglang==0.17.1 cargo-zigbuild==0.25.1
#   tools/build_appimage.sh
#
# L'éditeur de liens de Zig vise glibc 2.35 quel que soit le système de construction : l'AppImage tourne sur
# Ubuntu 22.04, Debian 12, Fedora 36 et plus récents. Les bibliothèques clavier (xkbcommon) viennent des paquets
# d'Ubuntu 22.04, vérifiés par leur empreinte ; libxcb, Vulkan et OpenGL restent ceux du système, liés au pilote graphique.
#
# Builds dist/AtlasPCMonitor-<version>-x86_64.AppImage: Atlas PC Monitor as a report viewer (commands above).
#
# Zig's linker targets glibc 2.35 whatever the build system: the AppImage runs on Ubuntu 22.04, Debian 12, Fedora 36
# and later. The keyboard libraries (xkbcommon) come from Ubuntu 22.04 packages, checked against their fingerprint;
# libxcb, Vulkan and OpenGL remain the system's own, tied to the graphics driver.
set -euo pipefail
cd "$(dirname "$0")/.."

GLIBC=2.35
TRIPLE=x86_64-unknown-linux-gnu
UBUNTU=http://archive.ubuntu.com/ubuntu
RUNTIME_VERSION=20251108
RUNTIME_SHA256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
RUNTIME_URL=https://github.com/AppImage/type2-runtime/releases/download/$RUNTIME_VERSION/runtime-x86_64

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
WORK=target/appimage
APPDIR=$WORK/AtlasPCMonitor.AppDir
RUNTIME=$WORK/runtime-$RUNTIME_VERSION
LIBS=$WORK/jammy/usr/lib/x86_64-linux-gnu
TARGET=dist/AtlasPCMonitor-$VERSION-x86_64.AppImage

for need in mksquashfs patchelf cargo-zigbuild dpkg-deb curl; do
    command -v "$need" >/dev/null || { echo "$need manque (voir l'en-tête de ce script). — $need is missing (see the header)." >&2; exit 1; }
done
mkdir -p "$WORK/deb" dist

echo "1/4 Runtime + bibliothèques — runtime + libraries…"
[ -f "$RUNTIME" ] || curl -fsSL -o "$RUNTIME" "$RUNTIME_URL"
echo "$RUNTIME_SHA256  $RUNTIME" | sha256sum --check --quiet
if [ ! -e "$LIBS/libxkbcommon.so.0" ]; then
    curl -fsSL "$UBUNTU/dists/jammy/main/binary-amd64/Packages.gz" | gunzip > "$WORK/Packages"
    field() { awk -v p="$1" -v f="$2:" '$1=="Package:"{k=($2==p)} k&&$1==f{print $2}' "$WORK/Packages"; }
    for package in libxcb1 libxcb1-dev libxcb-xkb1 libxkbcommon0 libxkbcommon-dev libxkbcommon-x11-0 libxkbcommon-x11-dev; do
        curl -fsSL -o "$WORK/deb/$package.deb" "$UBUNTU/$(field $package Filename)"
        echo "$(field $package SHA256)  $WORK/deb/$package.deb" | sha256sum --check --quiet
        dpkg-deb -x "$WORK/deb/$package.deb" "$WORK/jammy"
    done
fi

echo "2/4 Compilation — build…"
RUSTFLAGS="-L native=$PWD/$LIBS" cargo zigbuild --release --target "$TRIPLE.$GLIBC" -p atlas-gui -p atlas-cli

echo "3/4 Dossier de l'application — application folder…"
rm -rf -- "$APPDIR"  # dossier de construction de ce script uniquement — this script's build folder only
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/lib" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/256x256/apps" "$APPDIR/usr/share/doc/atlas-pc-monitor"
install -m 755 "target/$TRIPLE/release/AtlasPCMonitor" "target/$TRIPLE/release/AtlasPCMonitor-CLI" "$APPDIR/usr/bin/"
for lib in libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1; do
    install -m 644 "$LIBS/$lib" "$APPDIR/usr/lib/$lib"
    patchelf --set-rpath '$ORIGIN' "$APPDIR/usr/lib/$lib"
done
patchelf --set-rpath '$ORIGIN/../lib' "$APPDIR/usr/bin/AtlasPCMonitor"
install -m 755 packaging/linux/AppRun "$APPDIR/AppRun"
install -m 644 packaging/linux/atlas-pc-monitor.desktop packaging/linux/atlas-pc-monitor.png "$APPDIR/"
cp "$APPDIR/atlas-pc-monitor.desktop" "$APPDIR/usr/share/applications/"
cp "$APPDIR/atlas-pc-monitor.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/"
ln -s atlas-pc-monitor.png "$APPDIR/.DirIcon"
cp LICENSE THIRD-PARTY-NOTICES.md licenses/THIRD-PARTY-LICENSES.txt crates/core/assets/fonts/OFL-*.txt "$APPDIR/usr/share/doc/atlas-pc-monitor/"
for package in libxkbcommon0 libxcb-xkb1; do
    cp -L "$WORK/jammy/usr/share/doc/$package/copyright" "$APPDIR/usr/share/doc/atlas-pc-monitor/$package.txt"
done

echo "4/4 Image squashfs + runtime…"
mksquashfs "$APPDIR" "$WORK/image.squashfs" -root-owned -noappend -comp zstd -Xcompression-level 19 -quiet -no-progress
cat "$RUNTIME" "$WORK/image.squashfs" > "$TARGET.part"
chmod +x "$TARGET.part"
mv "$TARGET.part" "$TARGET"
echo "AppImage : $TARGET ($(du -h "$TARGET" | cut -f1))"
