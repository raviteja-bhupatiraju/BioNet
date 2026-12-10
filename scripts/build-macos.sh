#!/bin/bash
# Build BioNet for macOS: dist/macos/BioNet.app and dist/macos/BioNet-<version>-<arch>.dmg.
# Run it on a Mac (macOS 11 or newer, Apple Silicon or Intel) from a Terminal, in or outside the source folder.
#
#   scripts/build-macos.sh                          build for this Mac, bundle the Julia found on PATH (or juliaup's)
#   scripts/build-macos.sh --download-julia 1.13.3  download official Julia 1.13.3 (checksum-verified) and bundle it
#   scripts/build-macos.sh --julia DIR              bundle the Julia installation in DIR (the folder with bin/julia)
#   scripts/build-macos.sh --no-julia               no Julia inside: BioNet uses $BIONET_JULIA, else its built-in engine
#   scripts/build-macos.sh --arch x86_64            build for Intel Macs (works from Apple Silicon too)
#   scripts/build-macos.sh --sign "Developer ID Application: NAME (TEAMID)" [--notarize PROFILE]
#                                                   sign (and notarize) for other people's Macs; default is ad-hoc
#   scripts/build-macos.sh --fast                   thin LTO: quicker build, slightly slower app
#   scripts/build-macos.sh --no-dmg                 stop after BioNet.app
#
# Needs the Xcode Command Line Tools (xcode-select --install) and Rust (https://rustup.rs).
# Written for the bash 3.2 that ships with macOS; stops at the first error with a message saying what to do.
set -euo pipefail

die() { printf '\nbuild-macos: %s\n' "$*" >&2; exit 1; }
step() { printf '\n== %s\n' "$*"; }

ROOT="$(cd "$(dirname "$0")/.." && pwd -P)"
ARCH="" JULIA_DIR="" JULIA_VERSION="" NO_JULIA=0 SIGN_ID="" NOTARY_PROFILE="" FAST=0 MAKE_DMG=1

while [ $# -gt 0 ]; do
  case "$1" in
    --arch) [ $# -ge 2 ] || die "--arch needs arm64 or x86_64"; ARCH="$2"; shift 2 ;;
    --julia) [ $# -ge 2 ] || die "--julia needs a folder"; JULIA_DIR="$2"; shift 2 ;;
    --download-julia) [ $# -ge 2 ] || die "--download-julia needs a version such as 1.13.3"; JULIA_VERSION="$2"; shift 2 ;;
    --no-julia) NO_JULIA=1; shift ;;
    --sign) [ $# -ge 2 ] || die "--sign needs a signing identity"; SIGN_ID="$2"; shift 2 ;;
    --notarize) [ $# -ge 2 ] || die "--notarize needs a notarytool keychain profile name"; NOTARY_PROFILE="$2"; shift 2 ;;
    --fast) FAST=1; shift ;;
    --no-dmg) MAKE_DMG=0; shift ;;
    -h|--help) awk 'NR == 1 { next } /^#/ { sub(/^# ?/, ""); print; next } { exit }' "$0"; exit 0 ;;
    *) die "unknown option: $1 (see --help)" ;;
  esac
done

# ------------------------------------------------------------------------------------------------ checks
step "Checking the build machine"
[ "$(uname -s)" = Darwin ] || die "this script runs on macOS only (Windows: scripts/build-release.ps1)"
[ -f "$ROOT/Cargo.toml" ] && [ -f "$ROOT/engine-julia/src/main.jl" ] || die "BioNet source not found at $ROOT"
xcode-select -p >/dev/null 2>&1 || die "the Xcode Command Line Tools are missing: run  xcode-select --install  and try again"
for tool in cargo codesign ditto sips iconutil plutil hdiutil shasum file lipo xattr curl; do
  command -v "$tool" >/dev/null 2>&1 || die "'$tool' not found (cargo: install Rust from https://rustup.rs, then open a new Terminal)"
done

[ -n "$ARCH" ] || ARCH="$(uname -m)"
case "$ARCH" in
  arm64|aarch64) ARCH=arm64; TRIPLE=aarch64-apple-darwin; JL_ARCH=aarch64; JL_DIR=aarch64; JL_SUFFIX=macaarch64 ;;
  x86_64|x64|intel) ARCH=x86_64; TRIPLE=x86_64-apple-darwin; JL_ARCH=x86_64; JL_DIR=x64; JL_SUFFIX=mac64 ;;
  *) die "unknown --arch '$ARCH' (use arm64 or x86_64)" ;;
esac
n=0
[ -z "$JULIA_DIR" ] || n=$((n + 1))
[ -z "$JULIA_VERSION" ] || n=$((n + 1))
[ "$NO_JULIA" = 0 ] || n=$((n + 1))
[ "$n" -le 1 ] || die "use only one of --julia, --download-julia and --no-julia"
[ -z "$NOTARY_PROFILE" ] || [ -n "$SIGN_ID" ] || die "--notarize needs --sign with a Developer ID Application identity"
[ -z "$NOTARY_PROFILE" ] || [ "$MAKE_DMG" = 1 ] || die "--notarize notarizes the disk image; drop --no-dmg"

VERSION="$(awk '/^\[workspace\.package\]/ { p = 1; next } /^\[/ { p = 0 } p && /^version *=/ { gsub(/.*= *"|".*/, ""); print; exit }' "$ROOT/Cargo.toml")"
[ -n "$VERSION" ] || die "could not read the version from [workspace.package] in Cargo.toml"

OUT="$ROOT/dist/macos"
APP="$OUT/BioNet.app"
RES="$APP/Contents/Resources"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/bionet-macos.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
echo "BioNet $VERSION for $ARCH ($TRIPLE); output in $OUT"

# ------------------------------------------------------------------------------------------------ Julia to bundle
# The folder holding bin/julia for a working julia program, after checking its version (>= 1.13) and CPU.
# Through juliaup's launcher this is the real installation.
julia_home() {
  local exe="$1" info ok arch home
  # Tagged lines, so that anything else a launcher prints (juliaup's notices) is ignored.
  info="$("$exe" --startup-file=no -e 'println("@bn-ok ", VERSION >= v"1.13" ? "ok" : "old"); println("@bn-arch ", Sys.ARCH); println("@bn-home ", dirname(Sys.BINDIR))')" \
    || die "could not run $exe"
  ok="$(printf '%s\n' "$info" | sed -n 's/^@bn-ok //p')"
  arch="$(printf '%s\n' "$info" | sed -n 's/^@bn-arch //p')"
  home="$(printf '%s\n' "$info" | sed -n 's/^@bn-home //p')"
  [ "$ok" = ok ] || die "$exe is older than Julia 1.13 (BioNet's engine needs 1.13 or newer)"
  [ "$arch" = "$JL_ARCH" ] || die "$exe is a $arch build but this build is for $JL_ARCH: use --download-julia VERSION"
  [ -x "$home/bin/julia" ] || die "no bin/julia in $home"
  printf '%s\n' "$home"
}

if [ "$NO_JULIA" = 0 ]; then
  step "Finding Julia to bundle"
  if [ -n "$JULIA_VERSION" ]; then
    printf '%s' "$JULIA_VERSION" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+(-[A-Za-z0-9.]+)?$' || die "bad Julia version '$JULIA_VERSION' (example: 1.13.3)"
    MINOR="$(printf '%s' "$JULIA_VERSION" | cut -d. -f1,2)"
    TARBALL="julia-$JULIA_VERSION-$JL_SUFFIX.tar.gz"
    URL="https://julialang-s3.julialang.org/bin/mac/$JL_DIR/$MINOR/$TARBALL"
    echo "Downloading $URL"
    curl -fL --retry 3 --proto '=https' -o "$WORK/$TARBALL" "$URL" || die "download failed: $URL (check the version at https://julialang.org/downloads)"
    curl -fsL --retry 3 --proto '=https' -o "$WORK/julia.sha256" "https://julialang-s3.julialang.org/bin/checksums/julia-$JULIA_VERSION.sha256" \
      || die "could not download the official checksum list for Julia $JULIA_VERSION; install Julia and use --julia DIR instead"
    want="$(awk -v f="$TARBALL" '$2 == f || $2 == "*" f { print $1 }' "$WORK/julia.sha256")"
    [ -n "$want" ] || die "$TARBALL is not in the official checksum list"
    got="$(shasum -a 256 "$WORK/$TARBALL" | awk '{ print $1 }')"
    [ "$want" = "$got" ] || die "checksum mismatch for $TARBALL (expected $want, got $got)"
    echo "Checksum OK"
    mkdir "$WORK/jl"
    tar -xzf "$WORK/$TARBALL" -C "$WORK/jl"
    exe="$(find "$WORK/jl" -maxdepth 6 -type f -path '*/bin/julia' | head -n 1)"
    [ -n "$exe" ] || die "the Julia archive has no bin/julia"
    JULIA_DIR="$(julia_home "$exe")"
  elif [ -n "$JULIA_DIR" ]; then
    [ -x "$JULIA_DIR/bin/julia" ] || die "$JULIA_DIR/bin/julia not found (for Julia-1.13.app give .../Julia-1.13.app/Contents/Resources/julia)"
    JULIA_DIR="$(julia_home "$JULIA_DIR/bin/julia")"
  else
    exe="$(command -v julia || true)"
    if [ -z "$exe" ] && [ -x "$HOME/.juliaup/bin/julia" ]; then exe="$HOME/.juliaup/bin/julia"; fi
    [ -n "$exe" ] || die "no julia found. Use --download-julia 1.13.3, or --julia DIR, or --no-julia"
    JULIA_DIR="$(julia_home "$exe")"
  fi
  echo "Bundling Julia from $JULIA_DIR ($(du -sh "$JULIA_DIR" | awk '{ print $1 }'))"
fi

# ------------------------------------------------------------------------------------------------ Rust build
step "Building the Rust programs (release build; the first one takes a while)"
if command -v rustup >/dev/null 2>&1; then
  installed="$(rustup target list --installed)"
  case "$(printf '\n%s\n' "$installed")" in
    *"
$TRIPLE
"*) ;;
    *) rustup target add "$TRIPLE" ;;
  esac
fi
export CARGO_TARGET_DIR="$ROOT/target-mac"
export MACOSX_DEPLOYMENT_TARGET=11.0
if [ "$FAST" = 1 ]; then
  export CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
else
  export CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
fi
(cd "$ROOT" && cargo build --release --target "$TRIPLE" -p bionet-app -p bionet-host -p bionet-codegen-julia)
BIN="$CARGO_TARGET_DIR/$TRIPLE/release"
for b in bionet-app bionet-cli bionet-codegen-julia; do
  [ -x "$BIN/$b" ] || die "missing $BIN/$b after the build"
done

# ------------------------------------------------------------------------------------------------ app bundle
step "Assembling BioNet.app"
mkdir -p "$OUT"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$RES"
for b in bionet-app bionet-cli bionet-codegen-julia; do
  ditto "$BIN/$b" "$APP/Contents/MacOS/$b"
done

# The same files as the Windows installer (installer/bionet.iss, [Files]). The app finds them in Contents/Resources.
ditto "$ROOT/engine-julia" "$RES/engine-julia"
find "$RES/engine-julia" -name Manifest.toml -delete   # as the installer: no GPU (CUDA) environment, no manifest needed
if [ -d "$RES/engine-julia/bench" ]; then find "$RES/engine-julia/bench" -name 'results-*' -delete; fi
rm -f "$RES/engine-julia/tools/dn1.sh"
ditto "$ROOT/components" "$RES/components"
for d in lessons examples book/reference/out; do
  if [ -d "$ROOT/$d" ]; then ditto "$ROOT/$d" "$RES/$d"; fi
done
[ -f "$ROOT/docs/html/student-guide.html" ] || die "docs/html is missing; build it first with scripts/build-docs.sh"
ditto "$ROOT/docs/html" "$RES/docs/html"
rm -rf "$RES/docs/html/companion"
if [ -f "$ROOT/crates/bionet-app/assets/fonts/OFL-Inter.txt" ]; then
  mkdir -p "$RES/licenses"
  ditto "$ROOT/crates/bionet-app/assets/fonts/OFL-Inter.txt" "$RES/licenses/OFL-Inter.txt"
fi

if [ "$NO_JULIA" = 0 ]; then
  ditto "$JULIA_DIR" "$RES/julia"   # the app uses Contents/Resources/julia/bin/julia before any other Julia
  # A signed bundle may not contain symbolic links that point outside it: replace those with copies.
  find "$RES/julia" -type l | while IFS= read -r link; do
    target="$(readlink "$link")"
    case "$target" in
      /*) resolved="$target" ;;
      *) dir="$( (cd "$(dirname "$link")" && cd "$(dirname "$target")" && pwd -P) 2>/dev/null || true)"
         resolved="${dir:-/nonexistent}/$(basename "$target")" ;;
    esac
    case "$resolved" in
      "$RES"/*) ;;
      *) [ -e "$resolved" ] || die "Julia has a broken link $link -> $target"
         rm -f "$link"
         ditto "$resolved" "$link" ;;
    esac
  done
fi
find "$APP" -name .DS_Store -delete

# Icon: scaled from the 1024 px PNG with tools built into macOS.
SRC_PNG="$ROOT/crates/bionet-app/assets/icon/bionet-1024.png"
[ -f "$SRC_PNG" ] || die "missing $SRC_PNG"
ICONSET="$WORK/bionet.iconset"
mkdir "$ICONSET"
for s in 16 32 128 256 512; do
  sips -z "$s" "$s" "$SRC_PNG" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -z $((s * 2)) $((s * 2)) "$SRC_PNG" --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$RES/bionet.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleDisplayName</key><string>BioNet</string>
  <key>CFBundleExecutable</key><string>bionet-app</string>
  <key>CFBundleIconFile</key><string>bionet</string>
  <key>CFBundleIdentifier</key><string>org.bionet.app</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>BioNet</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.education</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$APP/Contents/Info.plist" >/dev/null || die "Info.plist is not valid"

# ------------------------------------------------------------------------------------------------ run checks
# Before signing, so that nothing the checks might write can break the signature.
step "Checking the bundle"
for b in bionet-app bionet-cli bionet-codegen-julia; do
  archs="$(lipo -archs "$APP/Contents/MacOS/$b")"
  [ "$archs" = "$ARCH" ] || die "$b is built for '$archs', expected $ARCH"
done
for f in engine-julia/src/main.jl engine-julia/Project.toml components docs/html/student-guide.html bionet.icns; do
  [ -e "$RES/$f" ] || die "missing Contents/Resources/$f"
done
if [ "$ARCH" = "$(uname -m)" ]; then
  "$APP/Contents/MacOS/bionet-codegen-julia" --help >/dev/null || die "bionet-codegen-julia --help failed"
  "$APP/Contents/MacOS/bionet-app" --help >/dev/null || die "bionet-app --help failed"
  if [ "$NO_JULIA" = 0 ]; then
    echo "Loading the engine with the bundled Julia (compiles it once into ~/.julia; can take a minute)"
    (cd "$RES" && ./julia/bin/julia --startup-file=no --project=engine-julia -e 'using BioNetEngine; println("engine loads: ok")') \
      || die "the bundled Julia could not load engine-julia"
  fi
else
  echo "Built for $ARCH on a $(uname -m) Mac: skipped running the programs (checked their CPU type only)"
fi
[ ! -e "$RES/engine-julia/Manifest.toml" ] || rm -f "$RES/engine-julia/Manifest.toml"

# ------------------------------------------------------------------------------------------------ signing
# Apple Silicon runs only signed code. Without --sign everything is signed ad-hoc: right for the Mac that built it.
step "Signing"
xattr -cr "$APP"   # extended attributes (e.g. quarantine on a downloaded Julia) are not allowed in a signed bundle
if [ -z "$SIGN_ID" ]; then
  codesign --force --sign - "$APP/Contents/MacOS/bionet-cli"
  codesign --force --sign - "$APP/Contents/MacOS/bionet-codegen-julia"
  codesign --force --sign - "$APP"
else
  identities="$(security find-identity -v -p codesigning)"
  case "$identities" in *"$SIGN_ID"*) ;; *) die "signing identity not found in your keychain: $SIGN_ID" ;; esac
  ENT="$WORK/julia.entitlements"
  cat > "$ENT" <<'ENTS'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>com.apple.security.cs.allow-jit</key><true/>
  <key>com.apple.security.cs.allow-unsigned-executable-memory</key><true/>
  <key>com.apple.security.cs.disable-library-validation</key><true/>
</dict>
</plist>
ENTS
  sign() { codesign --force --timestamp --options runtime --sign "$SIGN_ID" "$@"; }
  # Inside out: every Mach-O file under Resources (Julia's programs and libraries), the helpers, then the app.
  # Julia compiles code while it runs and loads libraries it compiled itself, hence the entitlements for its programs.
  count=0
  while IFS= read -r -d '' f; do
    kind="$(file -b "$f")"
    case "$kind" in
      *Mach-O*executable*) sign --entitlements "$ENT" "$f"; count=$((count + 1)) ;;
      *Mach-O*) sign "$f"; count=$((count + 1)) ;;
    esac
  done < <(find "$RES" -type f -print0)
  echo "Signed $count programs and libraries under Resources"
  sign "$APP/Contents/MacOS/bionet-cli"
  sign "$APP/Contents/MacOS/bionet-codegen-julia"
  sign "$APP"
fi
codesign --verify --deep --strict --verbose=1 "$APP"

# ------------------------------------------------------------------------------------------------ disk image
if [ "$MAKE_DMG" = 1 ]; then
  step "Making the disk image"
  DMG="$OUT/BioNet-$VERSION-$ARCH.dmg"
  STAGE="$WORK/dmg"
  mkdir "$STAGE"
  ditto "$APP" "$STAGE/BioNet.app"
  ln -s /Applications "$STAGE/Applications"
  rm -f "$DMG"
  hdiutil create -volname "BioNet $VERSION" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$DMG" >/dev/null
  if [ -n "$SIGN_ID" ]; then codesign --force --timestamp --sign "$SIGN_ID" "$DMG"; fi
  if [ -n "$NOTARY_PROFILE" ]; then
    step "Notarizing (uploads the disk image to Apple and waits for the answer)"
    xcrun notarytool submit "$DMG" --keychain-profile "$NOTARY_PROFILE" --wait
    xcrun stapler staple "$DMG"
    spctl --assess --type open --context context:primary-signature --verbose=2 "$DMG"
  fi
fi

step "Done"
printf '%-12s %s (%s)\n' "App:" "$APP" "$(du -sh "$APP" | awk '{ print $1 }')"
if [ "$MAKE_DMG" = 1 ]; then printf '%-12s %s (%s)\n' "Disk image:" "$DMG" "$(du -h "$DMG" | awk '{ print $1 }')"; fi
if [ -z "$SIGN_ID" ]; then
  echo "Signed ad-hoc: it opens on this Mac. On another Mac, after copying BioNet to Applications, run once:"
  echo "  xattr -dr com.apple.quarantine /Applications/BioNet.app"
fi
