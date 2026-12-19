#!/usr/bin/env bash
# Build on x86_64 Debian trixie with the dependencies in appimage/README.md.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
out="$root/dist"
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
base="${SYSROOT:-}/usr"
lib="$base/lib/x86_64-linux-gnu"
image=$out/NEXUS-0.1.1-x86_64.AppImage
app="$work/NEXUS.AppDir"
prefix="$app/usr"
runtime="$work/runtime"
if [[ -n ${RUNTIME_FILE:-} ]];then
 cp "$RUNTIME_FILE" "$runtime"
else
 curl -fsSL --retry 3 https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 -o "$runtime"
fi
echo "617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  $runtime" | sha256sum -c -
cargo build --release --locked
bin="${CARGO_TARGET_DIR:-target}/release"
mkdir -p "$prefix"/{bin,lib,libexec,share/glib-2.0/schemas,share/doc/nexus}
install -m755 appimage/{AppRun,launcher,integrate} uninstall.sh "$app/"
cp -r systemd "$app/"
cp assets/pl.nexus.Synergia.{desktop,svg} "$app/"
ln -s pl.nexus.Synergia.svg "$app/.DirIcon"
cp -r assets/pl.nexus.Synergia.svg "$prefix/share/"
install -Dm644 assets/pl.nexus.Synergia.svg "$prefix/share/icons/hicolor/scalable/apps/pl.nexus.Synergia.svg"
install -Dm644 assets/pl.nexus.Synergia.desktop "$prefix/share/applications/pl.nexus.Synergia.desktop"
install -m755 "$bin/nexus" "$prefix/bin/nexus"
install -m755 "$bin/nexus-gtk" "$prefix/bin/nexus-gtk.bin"
install -m755 appimage/tool "$prefix/bin/nexus-gtk"
for name in secret-tool notify-send gdbus;do
 install -m755 "$base/bin/$name" "$prefix/libexec/$name"
 install -m755 appimage/tool "$prefix/bin/$name"
done
cp -L "$lib/gdk-pixbuf-2.0/gdk-pixbuf-query-loaders" "$lib"/gdk-pixbuf-2.0/*/loaders/libpixbufloader_svg.so "$prefix/libexec/"
cp "$base/share/glib-2.0/schemas"/org.gtk.gtk4*.xml "$prefix/share/glib-2.0/schemas/"
glib-compile-schemas "$prefix/share/glib-2.0/schemas"
cp LICENSE assets/LICENSE-Lucide THIRD-PARTY-NOTICES.txt "$prefix/share/doc/nexus/"
cp /usr/share/common-licenses/{LGPL-2,LGPL-2.1,LGPL-3,GPL-2,GPL-3,Apache-2.0} "$prefix/share/doc/nexus/"
ldd "$prefix/bin/nexus-gtk.bin" "$prefix/libexec/"* > "$work/libs"
if grep 'not found' "$work/libs";then exit 1;fi
awk '$2=="=>" && $3 ~ /^\// {print $1, $3}' "$work/libs" | sort -u > "$work/list"
while read -r name file;do
 case "$name" in libc.so.*|libpthread.so.*|libm.so.*|libdl.so.*|libresolv.so.*|librt.so.*|libgcc_s.so.*|libstdc++.so.*) continue;; esac
 cp -L "$file" "$prefix/lib/$name"
done <"$work/list"
python3 appimage/notices.py "$base" "$prefix"
desktop-file-validate "$app/pl.nexus.Synergia.desktop"
mksquashfs "$app" "$work/fs" -comp zstd -b 131072 -noappend -all-root -no-xattrs -no-progress -processors 4
cat "$runtime" "$work/fs" > "$image.new"
chmod 755 "$image.new"
mv -f "$image.new" "$image"
cd "$out"
sha256sum "${image##*/}" > "${image##*/}.sha256"
"$image" --appimage-extract-and-run --version

