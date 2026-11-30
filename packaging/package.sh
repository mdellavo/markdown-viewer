#!/usr/bin/env bash
# Package a release build for one target into dist/:
#   markdown-viewer-<target>.tar.gz   (binary, docs, completions, man page,
#   and on Linux the desktop entry and icon)
#   and on Linux also a .deb and an .rpm,
# each with a .sha256 checksum next to it.
#
# Usage: packaging/package.sh <target>   (after cargo build --release --target <target>)
#        packaging/package.sh <target> native   (Linux: after cargo build --release
#          --target <target> --features native --target-dir target/native)
#   The second makes markdown-viewer-native-<target>.tar.gz and a
#   markdown-viewer-native .deb and .rpm (native windows; need WebKitGTK).
# Linux packages need cargo-deb and cargo-generate-rpm installed.
set -euo pipefail

target=$1
variant=${2:-}
cd "$(dirname "$0")/.."
mkdir -p dist

if [ "$variant" = native ]; then
  name=markdown-viewer-native-$target
  binary=target/native/$target/release/markdown-viewer
else
  name=markdown-viewer-$target
  binary=target/$target/release/markdown-viewer
fi
rm -rf "$name"
mkdir "$name"
cp "$binary" README.md LICENSE CHANGELOG.md "$name"/
cp -R completions man "$name"/
# The desktop entry and icon (used by the AUR package; Linux only).
case "$target" in
  *-linux-*)
    mkdir "$name/desktop"
    cp packaging/linux/markdown-viewer.desktop "$name/desktop/"
    cp assets/macos/AppIcon.svg "$name/desktop/markdown-viewer.svg"
    ;;
esac
tar czf "dist/$name.tar.gz" "$name"
rm -rf "$name"

case "$target" in
  *-linux-*)
    version=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
    arch=${target%%-*}
    debarch=$([ "$arch" = x86_64 ] && echo amd64 || echo arm64)
    if [ "$variant" = native ]; then
      # cargo-deb takes the binary from the usual place: put the native one
      # there for the variant, then the plain one back.
      plain=target/$target/release/markdown-viewer
      [ -f "$plain" ] && mv "$plain" "$plain.plain"
      mkdir -p "$(dirname "$plain")"
      cp "$binary" "$plain"
      deb=$(cargo deb --target "$target" --variant native --no-build --no-strip --output "dist/" | tail -1)
      cargo generate-rpm --target "$target" --variant native \
        -o "dist/markdown-viewer-native-${version}-1.${arch}.rpm"
      rm "$plain"
      [ -f "$plain.plain" ] && mv "$plain.plain" "$plain"
      mv "$deb" "dist/markdown-viewer-native_${version}_${debarch}.deb"
    else
      deb=$(cargo deb --target "$target" --no-build --no-strip --output "dist/" | tail -1)
      mv "$deb" "dist/markdown-viewer_${version}_${debarch}.deb"
      cargo generate-rpm --target "$target" -o "dist/markdown-viewer-${version}-1.${arch}.rpm"
    fi
    ;;
esac

cd dist
# This run's files: the native variant's, or the others.
for f in *; do
  case "$f" in *.sha256) continue ;; esac
  case "$f" in
    markdown-viewer-native*) [ "$variant" = native ] || continue ;;
    *) [ "$variant" = native ] && continue ;;
  esac
  shasum -a 256 "$f" > "$f.sha256"
done
ls -l
