#!/usr/bin/env bash
# Build one release package into dist/. Run it from inside the matching
# container (packaging/build-all.sh does this with podman) or CI image:
#
#   deb      ubuntu:22.04          -> works on Debian 12+ and Ubuntu 22.04+
#   rpm      fedora:latest
#   arch     archlinux:base-devel
#   appimage ubuntu:22.04          -> one file that runs on almost any x86-64 Linux
#   windows  fedora:latest         (MinGW cross build, 64-bit Windows 10/11)
#   mac      a Mac (GitHub's macOS runner) -> Universal .dmg (Apple Silicon + Intel), ad-hoc signed
set -euo pipefail

target="${1:?usage: packaging/build.sh deb|rpm|arch|appimage|windows|mac}"
root="$(cd "$(dirname "$0")/.." && pwd)"
out="${OUT_DIR:-$root/dist}"
app=nubby-nibbles
version="$(grep -m1 '^version' "$root/Cargo.toml" | cut -d'"' -f2)"
export CARGO_TARGET_DIR="$root/target/pkg-$target"
mkdir -p "$out"
cd "$root"

stage_linux() {
  local d="$1"
  install -Dm755 "$CARGO_TARGET_DIR/release/neon-chomp" "$d/usr/bin/$app"
  install -Dm644 "packaging/$app.desktop" "$d/usr/share/applications/$app.desktop"
  for s in 16 32 48 64 128 256; do
    install -Dm644 "packaging/icons/$app-$s.png" "$d/usr/share/icons/hicolor/${s}x${s}/apps/$app.png"
  done
  install -Dm644 "packaging/icons/$app.png" "$d/usr/share/icons/hicolor/512x512/apps/$app.png"
  install -Dm644 README.md "$d/usr/share/doc/$app/README.md"
  install -Dm644 LICENSE "$d/usr/share/licenses/$app/LICENSE"
  install -Dm644 assets/audio/CREDITS.md "$d/usr/share/licenses/$app/MUSIC-CREDITS.md"
}

case "$target" in
deb)
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq
  apt-get install -y -qq curl ca-certificates build-essential pkg-config libasound2-dev >/dev/null
  if ! command -v cargo >/dev/null; then
    curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal >/dev/null
    . "$HOME/.cargo/env"
  fi
  cargo build --release --locked
  stage="$(mktemp -d)"
  stage_linux "$stage"
  install -Dm644 LICENSE "$stage/usr/share/doc/$app/copyright"
  mkdir -p "$stage/DEBIAN"
  cat > "$stage/DEBIAN/control" <<CTRL
Package: $app
Version: $version
Section: games
Priority: optional
Architecture: amd64
Depends: libc6 (>= 2.35), libgcc-s1, libasound2 | libasound2t64, libgl1, libx11-6, libxi6
Installed-Size: $(du -sk "$stage/usr" | cut -f1)
Maintainer: techytj <techytj@users.noreply.github.com>
Homepage: https://github.com/techytj/nubby-nibbles
Description: Neon maze-chase arcade game starring Nubby
 Guide Nubby through neon mazes, eat every dot, grab power pills to turn
 the tables on the four chasers, and earn your karate belts. Classic mode
 has fixed mazes; Random mode builds a new maze every level. Plays with
 keyboard, touch, or an Xbox / PlayStation controller.
CTRL
  dpkg-deb --root-owner-group --build "$stage" "$out/${app}_${version}_amd64.deb"
  ;;
appimage)
  # built on Ubuntu 22.04 so it needs only glibc 2.35; appimagetool runs
  # extracted, so no FUSE is needed inside the container
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq
  apt-get install -y -qq curl ca-certificates build-essential pkg-config libasound2-dev file >/dev/null
  if ! command -v cargo >/dev/null; then
    curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal >/dev/null
    . "$HOME/.cargo/env"
  fi
  cargo build --release --locked
  appdir="$(mktemp -d)/NubbyNibbles.AppDir"
  stage_linux "$appdir"
  cp "packaging/$app.desktop" "$appdir/$app.desktop"
  cp "packaging/icons/$app-256.png" "$appdir/$app.png"
  ln -sf "$app.png" "$appdir/.DirIcon"
  cat > "$appdir/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/nubby-nibbles" "$@"
RUN
  chmod +x "$appdir/AppRun"
  tool="$(mktemp -d)/appimagetool"
  curl -sSfL -o "$tool" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$tool"
  rm -f "$out/NubbyNibbles-$version-x86_64.AppImage"
  APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 "$tool" --no-appstream "$appdir" "$out/NubbyNibbles-$version-x86_64.AppImage" >/dev/null
  ;;
rpm)
  dnf install -y -q rust cargo alsa-lib-devel rpm-build >/dev/null
  cargo build --release --locked
  stage="$(mktemp -d)"
  stage_linux "$stage"
  rpmdir="$(mktemp -d)"
  rpmbuild -bb --quiet \
    --define "pkgversion $version" --define "stage $stage" --define "_rpmdir $rpmdir" \
    packaging/rpm/$app.spec
  find "$rpmdir" -name '*.rpm' -exec cp {} "$out/" \;
  ;;
arch)
  pacman -Syu --noconfirm --needed rust alsa-lib libx11 libxi libglvnd >/dev/null
  id builder >/dev/null 2>&1 || useradd -m builder
  work="$(mktemp -d)"
  sed "s/^pkgver=.*/pkgver=$version/" packaging/arch/PKGBUILD > "$work/PKGBUILD"
  chown -R builder "$work"
  chmod 777 "$out"
  su builder -c "cd '$work' && NUBBY_ROOT='$root' PKGDEST='$out' BUILDDIR='$work/build' makepkg -f --noconfirm"
  chown -R root:root "$out"
  ;;
windows)
  dnf install -y -q rust cargo rust-std-static-x86_64-pc-windows-gnu mingw64-gcc mingw64-winpthreads-static mingw32-nsis zip curl >/dev/null
  dnf install -y -q 7zip >/dev/null 2>&1 || dnf install -y -q p7zip p7zip-plugins >/dev/null
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
  cargo build --release --locked --target x86_64-pc-windows-gnu
  pkg="$(mktemp -d)/NubbyNibbles"
  mkdir -p "$pkg"
  cp "$CARGO_TARGET_DIR/x86_64-pc-windows-gnu/release/neon-chomp.exe" "$pkg/NubbyNibbles.exe"
  # (without the pictures)
  sed -E '/!\[/d; /^\| \| \|$/d; /^\| --- \| --- \|$/d; s/$/\r/' README.md > "$pkg/README.txt"
  sed 's/$/\r/' LICENSE > "$pkg/LICENSE.txt"
  sed 's/$/\r/' assets/audio/CREDITS.md > "$pkg/MUSIC-CREDITS.txt"
  # Mesa's software OpenGL renderer, used only when a PC's graphics driver
  # can't open the game window (virtual machines, missing drivers)
  mesa_ver=26.3.1
  mesa_sha=64e84cf13d67dd354640bf443ed0445e6a83afd06a5729f0750b3744d633b3f1
  mesa_7z="$(mktemp -d)/mesa.7z"
  curl -fsSL -o "$mesa_7z" "https://github.com/pal1000/mesa-dist-win/releases/download/$mesa_ver/mesa3d-$mesa_ver-release-msvc.7z"
  echo "$mesa_sha  $mesa_7z" | sha256sum -c - >/dev/null || { echo "Mesa download failed its checksum" >&2; exit 1; }
  sevenz="$(command -v 7z || command -v 7za || command -v 7zz)"
  "$sevenz" e -y -o"$pkg/mesa" "$mesa_7z" x64/opengl32.dll x64/libgallium_wgl.dll >/dev/null
  test -f "$pkg/mesa/opengl32.dll" && test -f "$pkg/mesa/libgallium_wgl.dll"
  sed 's/$/\r/' packaging/windows/THIRD-PARTY-NOTICES.txt > "$pkg/mesa/THIRD-PARTY-NOTICES.txt"
  rm -f "$mesa_7z"
  rm -f "$out/NubbyNibbles-$version-windows-x64.zip"
  (cd "$(dirname "$pkg")" && zip -qr "$out/NubbyNibbles-$version-windows-x64.zip" NubbyNibbles)
  # installer (per-user, no admin prompt): Start menu + optional desktop shortcut
  rm -f "$out/NubbyNibbles-$version-windows-x64-setup.exe"
  makensis -V2 -DVERSION="$version" -DSRC="$pkg" -DART="$root/packaging" \
    -DOUTFILE="$out/NubbyNibbles-$version-windows-x64-setup.exe" packaging/windows/installer.nsi
  ;;
mac)
  # Universal app: build both chips and join them with lipo
  export MACOSX_DEPLOYMENT_TARGET=11.0
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo build --release --locked --target aarch64-apple-darwin
  cargo build --release --locked --target x86_64-apple-darwin
  mac="$(mktemp -d)"
  bundle="$mac/Nubby Nibbles.app"
  mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
  lipo -create -output "$bundle/Contents/MacOS/neon-chomp" \
    "$CARGO_TARGET_DIR/aarch64-apple-darwin/release/neon-chomp" "$CARGO_TARGET_DIR/x86_64-apple-darwin/release/neon-chomp"
  sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$bundle/Contents/Info.plist"
  cp LICENSE "$bundle/Contents/Resources/"
  cp assets/audio/CREDITS.md "$bundle/Contents/Resources/MUSIC-CREDITS.md"
  iconset="$mac/NubbyNibbles.iconset"
  mkdir -p "$iconset"
  for s in 16 32 128 256 512; do
    sips -z $s $s "packaging/icons/$app.png" --out "$iconset/icon_${s}x${s}.png" >/dev/null
    d=$((s * 2))
    [ $d -le 512 ] && sips -z $d $d "packaging/icons/$app.png" --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
  done
  iconutil -c icns "$iconset" -o "$bundle/Contents/Resources/NubbyNibbles.icns"
  # ad-hoc signature (Apple Silicon will not run an unsigned binary); not notarized
  codesign --force --deep --sign - "$bundle"
  codesign --verify --deep "$bundle"
  lipo -info "$bundle/Contents/MacOS/neon-chomp"
  # disk image: the app plus a shortcut to Applications to drag it onto
  dmg="$mac/dmg"
  mkdir -p "$dmg"
  cp -R "$bundle" "$dmg/"
  ln -s /Applications "$dmg/Applications"
  rm -f "$out/NubbyNibbles-$version-macOS.dmg"
  hdiutil create -volname "Nubby Nibbles" -srcfolder "$dmg" -format UDZO -fs HFS+ "$out/NubbyNibbles-$version-macOS.dmg" >/dev/null
  ;;
*)
  echo "unknown target: $target" >&2
  exit 1
  ;;
esac
echo "built $target into $out"
