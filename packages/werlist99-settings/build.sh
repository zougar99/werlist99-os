#!/bin/bash
# Build script for werlist99-settings (Qt6/QML settings app).
# Requires: qtbase6-dev qtdeclarative6-dev qtwayland6 qt6-declarative-dev
# Usage: ./build.sh (produces werlist99-settings.deb in ../dist/)

set -euo pipefail

cd "$(dirname "$0")"

# compile QML to native binary (QML is source; native shell provided by QQuickWidget)
qmake6 -o build src/src.pro
make -j"$(nproc)" -C build

# assemble package
VERSION=1.0
rm -rf dist
mkdir -p "dist/usr/bin" "dist/usr/share/applications" "dist/usr/share/icons/hicolor/scalable/apps"

install -m755 build/werlist99-settings dist/usr/bin/
cp -r src/qml/* "dist/usr/share/werlist99-settings/" 2>/dev/null || true

cat > dist/usr/share/applications/werlist99-settings.desktop <<EOF
[Desktop Entry]
Name=Werlist99 Settings
Name[ar]=إعدادات Werlist99
Comment=System settings
Exec=werlist99-settings
Icon=werlist99-logo
Terminal=false
Type=Application
Categories=Settings;System;
EOF

dpkg-deb --build --root-owner-group dist \
    "werlist99-settings_${VERSION}_amd64.deb"
echo "Built: werlist99-settings_${VERSION}_amd64.deb"