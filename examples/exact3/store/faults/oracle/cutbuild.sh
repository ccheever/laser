set -eu
cat masks.lsrk generated.lsrk types.lsrk disk.lsrk paths.lsrk crash.lsrk snapshot.lsrk vendor/base/002/text.lsrk utf8.lsrk components.lsrk names.lsrk native.lsrk images.lsrk explorer.lsrk view.lsrk driver.lsrk subject.lsrk traversal.lsrk >"$S/cut.lsrk"
"$LASER" build "$S/cut.lsrk" --lean --release --target=native64 --emit-abi "$S/cut" --static-lib "$S/libcut.a" >"$S/cutbuild" 2>&1 || { head -6 "$S/cutbuild"; exit 1; }
head -4 "$S/cutbuild"
