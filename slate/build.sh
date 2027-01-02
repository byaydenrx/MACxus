#!/bin/zsh
# Builds what Slate needs for Xbox games, from pinned sources, into slate/out:
#   xodus-cli and xodus-service (nexus-backend 0.2.25 for Apple Silicon), and nine Windows files for the bottle.
# Needs: git, rustup's cargo, protobuf, cmake, autoconf, bison, and mingw-w64 (brew install protobuf cmake autoconf bison mingw-w64).
# WORK=<folder> keeps the sources somewhere else than slate/work.
set -eu
here="${0:A:h}"; work="${WORK:-$here/work}"; out="$here/out"; version=0.2.25-mac.7
export PATH="/opt/homebrew/opt/bison/bin:$PATH"
mkdir -p "$work"; cd "$work"

fetch() { # name, address, commit
  [[ -d $1 ]] || { git clone -q --filter=blob:none "$2" $1 && git -C $1 checkout -q $3 }
}
fetch nexus-backend https://github.com/domsvoboda/nexus-backend.git b109fdc9d8990eacd23a4536abade7f5e149ceb5
fetch nexus-wine https://github.com/domsvoboda/nexus-wine.git cfbbdc6f0de95ddd996d39b1e85d34130dcb633f
fetch nexus-xgameruntime https://github.com/domsvoboda/nexus-xgameruntime.git 276b40d7854be4e8d1bdd9a1f017bb4749e148ed
fetch nghttp2 https://github.com/nghttp2/nghttp2.git 85e300c79fb6dbcfa9c1013215c8710c1c2cd3d2
[[ $(git -C nexus-backend rev-parse HEAD) == b109fdc9d8990eacd23a4536abade7f5e149ceb5 ]] && git -C nexus-backend am -q "$here"/patches/nexus-backend/*.patch
git -C nexus-wine diff --quiet && git -C nexus-wine apply "$here/patches/nexus-wine.patch"
git -C nexus-xgameruntime diff --quiet && git -C nexus-xgameruntime apply "$here/patches/nexus-xgameruntime.patch"

# No folder names of the Mac this is built on in what comes out.
map="-ffile-prefix-map=$work=/src -ffile-prefix-map=$HOME=/home"
cores=$(( $(sysctl -n hw.ncpu) - 4 ))

backend() {
  cd nexus-backend
  RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$work=/src --remap-path-prefix=$HOME=/home" CFLAGS="$map" CARGO_TARGET_DIR=target/rel \
    cargo build -j $cores --release --locked --no-default-features --features xodus-cli/msixvc2-stage -p xodus-cli
}
windows() {
  mkdir -p build-xgr build-nghttp2
  toolchain="$work/nexus-xgameruntime/win64-target.cmake"
  cmake -S nexus-xgameruntime -B build-xgr -DCMAKE_BUILD_TYPE=Release -DCMAKE_TOOLCHAIN_FILE="$toolchain" -DNEXUS_WINE_SOURCE="$work/nexus-wine" -DCMAKE_C_FLAGS="$map" -DCMAKE_CXX_FLAGS="$map"
  cmake -S nghttp2 -B build-nghttp2 -DCMAKE_BUILD_TYPE=Release -DCMAKE_TOOLCHAIN_FILE="$toolchain" -DCMAKE_C_FLAGS="$map" \
    -DENABLE_LIB_ONLY=ON -DBUILD_SHARED_LIBS=ON -DBUILD_STATIC_LIBS=OFF
  cmake --build build-xgr -j 4; cmake --build build-nghttp2 -j 4
}
wine() {
  ( cd nexus-wine; [[ -f configure ]] || { tools/make_requests; tools/make_specfiles; dlls/winevulkan/make_vulkan; autoreconf -f } )
  mkdir -p build-wine; cd build-wine
  [[ -f Makefile ]] || ../nexus-wine/configure --enable-archs=x86_64 --disable-tests --without-x --without-freetype --without-gstreamer --without-vulkan --without-sdl --without-gnutls --without-cups
  for name in winhttp windows.web twinapi.appcore gamingtcui gameinput xinput1_3 windows.ui.core.textinput; do make -j 4 dlls/$name/x86_64-windows/$name.dll; done
}
( backend ) > backend.log 2>&1 & b=$!
( windows ) > windows.log 2>&1 & w=$!
( wine ) > wine.log 2>&1 & v=$!
wait $b || { tail -20 backend.log; exit 1 }
wait $w || { tail -20 windows.log; exit 1 }
wait $v || { tail -20 wine.log; exit 1 }

rm -rf "$out"; mkdir -p "$out/licenses"
cp nexus-backend/target/rel/release/xodus-cli "$out/"
for dll in build-xgr/bin/xgameruntime.dll build-nghttp2/lib/libnghttp2.dll build-wine/dlls/{winhttp/x86_64-windows/winhttp,windows.web/x86_64-windows/windows.web,twinapi.appcore/x86_64-windows/twinapi.appcore,gamingtcui/x86_64-windows/gamingtcui,gameinput/x86_64-windows/gameinput,windows.ui.core.textinput/x86_64-windows/windows.ui.core.textinput}.dll; do
  x86_64-w64-mingw32-strip -o "$out/${dll:t}" $dll
done
# GameInput's controller part. Under its own name, because the engine's xinput1_3 has to stay for the games that use it themselves.
x86_64-w64-mingw32-strip -o "$out/gameinputpads.dll" build-wine/dlls/xinput1_3/x86_64-windows/xinput1_3.dll
# Wine skips a file in system32 that says it is Wine's own, and uses the one that came with the engine. So these must not say so.
for dll in winhttp windows.web twinapi.appcore gamingtcui gameinput gameinputpads windows.ui.core.textinput; do
  [[ "$(dd if="$out/$dll.dll" bs=1 skip=64 count=16 2>/dev/null)" == "Wine builtin DLL" ]] && dd if=/dev/zero of="$out/$dll.dll" bs=1 seek=64 count=32 conv=notrunc 2>/dev/null
done
if command grep -l "Wine builtin DLL" "$out"/*.dll; then print "The files above would be ignored by Wine."; exit 1; fi
# The service is the same program under another name.
cp "$out/xodus-cli" "$out/xodus-service"
printf $version > "$out/version.txt"
cp nexus-backend/LICENSE "$out/licenses/nexus-backend-GPL-3.0.txt"
cp nexus-xgameruntime/LICENSE "$out/licenses/nexus-xgameruntime-LGPL-2.1.txt"
cp nexus-wine/COPYING.LIB "$out/licenses/wine-LGPL-2.1.txt"
cp nghttp2/COPYING "$out/licenses/nghttp2-MIT.txt"
if strings -a "$out"/xodus-cli "$out"/*.dll | command grep -F "$HOME"; then print "The files above name a folder of this Mac."; exit 1; fi
cd "$out"; rm -f "../slate-xbox-$version.zip"; zip -qry "../slate-xbox-$version.zip" .
shasum -a 256 "../slate-xbox-$version.zip"
