#!/bin/sh
# Construit les paquets Linux d'Atlas PC Monitor (visionneuse de rapports, comme l'AppImage) :
#   dist/atlas-pc-monitor_<version>-1_amd64.deb      Debian, Ubuntu, Linux Mint…
#   dist/atlas-pc-monitor-<version>-1.x86_64.rpm     Fedora, openSUSE, RHEL/Alma/Rocky 10…
#
#   tools/build_appimage.sh                (compile les programmes pour glibc 2.35)
#   tools/build_linux_packages.sh          (sudo apt install rpm)
#
# Les paquets installent l'application dans /opt/atlas-pc-monitor, la commande atlas-pc-monitor, une entrée de menu, son
# icône, et les licences dans /usr/share/doc. Les bibliothèques X11 et clavier sont celles du système ; OpenGL (EGL) est
# exigé, Vulkan seulement recommandé : l'interface prend l'un ou l'autre.
#
# Builds the Atlas PC Monitor Linux packages (report viewer, like the AppImage), with the commands above.
#
# The packages install the application in /opt/atlas-pc-monitor, the atlas-pc-monitor command, a menu entry, its icon, and
# the licenses in /usr/share/doc. The X11 and keyboard libraries are the system's; OpenGL (EGL) is required, Vulkan only
# recommended: the interface uses either one.
set -eu
cd "$(dirname "$0")/.."

NAME=atlas-pc-monitor
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
RELEASE=1
BIN=target/x86_64-unknown-linux-gnu/release
WORK=target/linux-packages
ROOT=$WORK/root
DEB="dist/${NAME}_${VERSION}-${RELEASE}_amd64.deb"
RPM="dist/${NAME}-${VERSION}-${RELEASE}.x86_64.rpm"
SUMMARY="Hardware inventory viewer for Atlas PC Monitor reports"
HOMEPAGE=https://github.com/Bulls64/atlas-pc-monitor
MAINTAINER="Bulls64 <45872843+Bulls64@users.noreply.github.com>"
debdeps="libc6 (>= 2.35), libxcb1, libxkbcommon0, libxkbcommon-x11-0, libegl1, libgl1-mesa-dri"
debrecommends="mesa-vulkan-drivers | vulkan-icd, xdg-desktop-portal | zenity"
rpmreqs="libc.so.6(GLIBC_2.35)(64bit) libxcb.so.1()(64bit) libxkbcommon.so.0()(64bit) libxkbcommon-x11.so.0()(64bit) libEGL.so.1()(64bit)"

for need in dpkg-deb rpmbuild; do
    command -v "$need" >/dev/null || { echo "$need manque (voir l'en-tête de ce script). — $need is missing (see the header)." >&2; exit 1; }
done
[ -x "$BIN/AtlasPCMonitor" ] || { echo "Lancez d'abord tools/build_appimage.sh. — Run tools/build_appimage.sh first." >&2; exit 1; }

echo "1/3 Arborescence du paquet — package tree…"
rm -rf -- target/linux-packages  # dossier de construction de ce script uniquement — this script's build folder only
mkdir -p dist "$ROOT/opt/$NAME" "$ROOT/usr/bin" "$ROOT/usr/share/applications" \
    "$ROOT/usr/share/icons/hicolor/256x256/apps" "$ROOT/usr/share/doc/$NAME"
install -m 755 "$BIN/AtlasPCMonitor" "$BIN/AtlasPCMonitor-CLI" "$ROOT/opt/$NAME/"
install -m 755 packaging/linux/atlas-pc-monitor "$ROOT/usr/bin/$NAME"
# Même entrée de menu que l'AppImage, lancée par la commande installée.
# Same menu entry as the AppImage, started by the installed command.
sed "s|^Exec=.*|Exec=$NAME %f|" packaging/linux/atlas-pc-monitor.desktop > "$ROOT/usr/share/applications/$NAME.desktop"
cp packaging/linux/atlas-pc-monitor.png "$ROOT/usr/share/icons/hicolor/256x256/apps/$NAME.png"
cp THIRD-PARTY-NOTICES.md CHANGELOG.md licenses/THIRD-PARTY-LICENSES.txt crates/core/assets/fonts/OFL-*.txt "$ROOT/usr/share/doc/$NAME/"
cp LICENSE "$ROOT/usr/share/doc/$NAME/copyright"
find "$ROOT" -type d -exec chmod 755 {} +
find "$ROOT/usr/share" -type f -exec chmod 644 {} +

echo "2/3 Paquet .deb…"
DEBROOT=$WORK/deb
cp -a "$ROOT" "$DEBROOT"
mkdir -p "$DEBROOT/DEBIAN"
size=$(du -sk "$DEBROOT" | cut -f1)
cat > "$DEBROOT/DEBIAN/control" <<EOF
Package: $NAME
Version: $VERSION-$RELEASE
Architecture: amd64
Maintainer: $MAINTAINER
Installed-Size: $size
Depends: $debdeps
Recommends: $debrecommends
Section: utils
Priority: optional
Homepage: $HOMEPAGE
Description: $SUMMARY
 Atlas PC Monitor inventories the hardware of Windows PCs and turns it into
 findings, upgrade advice and a printable intervention sheet. On Linux, it opens,
 compares, prints and exports (PDF, HTML, text) the JSON reports made on Windows.
EOF
dpkg-deb --root-owner-group -Zxz --build "$DEBROOT" "$DEB" >/dev/null

echo "3/3 Paquet .rpm…"
RPMTOP="$(pwd)/$WORK/rpm"
mkdir -p "$RPMTOP/SPECS"
cat > "$RPMTOP/SPECS/$NAME.spec" <<EOF
Name:           $NAME
Version:        $VERSION
Release:        $RELEASE
Summary:        $SUMMARY
License:        MIT AND Apache-2.0 AND OFL-1.1
URL:            $HOMEPAGE
BuildArch:      x86_64
# Dépendances déclarées à la main, les mêmes que pour le .deb. — Dependencies declared by hand, the same as for the .deb.
AutoReqProv:    no
Requires:       $rpmreqs
# Rendu logiciel si le poste n'a pas de pilote graphique (Fedora, openSUSE). — Software rendering without a graphics driver.
Recommends:     (mesa-vulkan-drivers or libvulkan_lvp)
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none

%description
Atlas PC Monitor inventories the hardware of Windows PCs and turns it into
findings, upgrade advice and a printable intervention sheet. On Linux, it opens,
compares, prints and exports (PDF, HTML, text) the JSON reports made on Windows.

%install
cp -a "$(pwd)/$ROOT/." %{buildroot}/

%files
/opt/$NAME
/usr/bin/$NAME
/usr/share/applications/$NAME.desktop
/usr/share/icons/hicolor/256x256/apps/$NAME.png
%doc /usr/share/doc/$NAME
EOF
rpmbuild --quiet --define "_topdir $RPMTOP" --define "_binary_payload w9.xzdio" -bb "$RPMTOP/SPECS/$NAME.spec"
cp "$RPMTOP/RPMS/x86_64/$NAME-$VERSION-$RELEASE.x86_64.rpm" "$RPM"

echo "Paquets : $DEB ($(du -h "$DEB" | cut -f1)), $RPM ($(du -h "$RPM" | cut -f1))"
