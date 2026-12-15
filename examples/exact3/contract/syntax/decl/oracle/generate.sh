unset CS_DECL_SKIP CS_DECL_PANIC CS_DECL_FALLBACK
ulimit -c 0
for driver in generate regressions scale; do
    rustc --edition 2024 -O -C panic=abort "$group/oracle/$driver.rs" "${deps[@]}" --extern cs_capture=libcs_capture.rlib --extern adapted=libadapted.rlib -L "$here" -o "$driver"
done
./regressions | tee regressions.log
python3 "$group/oracle/panics.py" | tee panics.log
rustc --edition 2024 -O "$group/oracle/bytes.rs" --extern syntax_ffi=libsyntax_ffi.rlib -L "$here" -o bytes
./bytes | tee bytes.log
python3 "$group/oracle/bypasses.py"
python3 -c 'import subprocess;subprocess.run(["./scale"],check=True,timeout=300)' | tee scale.log
python3 -c 'import subprocess;subprocess.run(["./generate","1000000"],check=True,timeout=5400)' | tee generated.log
