#!/bin/sh
# Makes an AppImage of target/release/rustrally: packaging/appimage.sh APPIMAGETOOL OUTPUT. The program needs nothing
# else beside it: the fonts and the translations are built in, and ALSA, udev, Vulkan, OpenGL, X11 and Wayland are
# those of the system.
set -eu
tool=$1
output=$(realpath -m "$2")
here=$(dirname "$0")
app=target/AppDir
rm -rf "$app"
mkdir -p "$app/usr/bin"
cp target/release/rustrally "$app/usr/bin/"
cp "$here/rustrally.desktop" "$app/"
cp assets/icon.png "$app/rustrally.png"
ln -s usr/bin/rustrally "$app/AppRun"
ARCH=x86_64 "$tool" --no-appstream "$app" "$output"
