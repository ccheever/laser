# Replay the same private probes on the installed parser after integration.
(
    set -euo pipefail
    source "$src/oracle/compile.sh"
    mkdir match_probe
    cp -R work/contract/syntax/src match_probe/lib
    cat "$group_src/oracle/edit_expose.rs" >> match_probe/lib/migrate.rs
    cd match_probe
    python3 -B - "$group_src/oracle" <<'PY'
from pathlib import Path
import sys
root=Path(sys.argv[1])
def function(file, signature):
    text=(root/file).read_text()
    start=text.index(signature)
    return text[start:text.index("\n}", start)+2]+"\n"
capture="".join("/// Capture the installed "+kind+" statement.\n"+function("parser_expose.rs","pub fn "+kind+"_capture(") for kind in ("match","branch","args","literal","declaration","resolve","signature","expectation","duplicates"))
assert capture.count("blocks::CstSink::default()")==3
with Path("lib/parser.rs").open("a") as out:
    out.write("\n"+capture.replace("blocks::CstSink::default()","blocks::CstSink::with_tokens(&p.tokens)"))
    out.write("/// Installed expression occurrence.\n"+function("parser_expose.rs","pub fn arg_position("))
    out.write("/// Installed after else capture.\n"+function("parser_expose.rs","pub fn after_else_capture("))
with Path("driver.rs").open("w") as out:
    out.write("use cs_capture as contract_syntax; use cs_capture::parser;\n")
    for name in ("put","text","arg_span","matches","branches","arguments","literals","spans","use_decl","uses","declarations","resolve_calls","signatures","expectations","expected"):
        out.write(function("control.rs","fn "+name+"("))
    out.write("fn main() { matches(); branches(); arguments(); literals(); uses(); declarations(); resolve_calls(); signatures(); expectations() }\n")
PY
    motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' -print | sort | head -1)
    rustc --edition 2024 -C panic=abort --crate-name cs_capture --crate-type rlib \
        lib/lib.rs "${deps[@]}" --extern "exact_motion=$motion" -L "$here" \
        --extern "syntax_ffi=$here/libsyntax_ffi.rlib" -o libcs_capture.rlib
    rustc --edition 2024 -C panic=abort driver.rs "${deps[@]}" -L "$here" \
        --extern cs_capture=libcs_capture.rlib -o driver
    ./driver
    cmp ../matches.bin matches.bin
    cmp ../branches.bin branches.bin
    cmp ../args.bin args.bin
    cmp ../literals.bin literals.bin
    cmp ../uses.bin uses.bin
    cmp ../declarations.bin declarations.bin
    cmp ../resolve.bin resolve.bin
    cmp ../signatures.bin signatures.bin
    cmp ../expected.bin expected.bin
    cmp ../dups.bin dups.bin
    cmp ../after_else.bin after_else.bin
)
(
    set -euo pipefail
    source "$src/oracle/compile.sh"
    motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' -print | sort | head -1)
    mkdir repair_probe
    cp -R "$RUST_TREE/contract/syntax/src" repair_probe/stock
    cp -R work/contract/syntax/src repair_probe/installed
    cd repair_probe
    echo 'fn main() { cs_repair::parser::repair_samples() }' > driver.rs
    for target in stock installed; do
        cat "$group_src/oracle/repair_probes.rs" >> "$target/parser.rs"
        rustc --edition 2024 -C panic=abort --crate-name cs_repair --crate-type rlib \
            "$target/lib.rs" "${deps[@]}" --extern "exact_motion=$motion" -L "$here" \
            --extern "syntax_ffi=$here/libsyntax_ffi.rlib" -o "$target/libcs_repair.rlib"
        rustc --edition 2024 -C panic=abort driver.rs "${deps[@]}" -L "$here" \
            --extern "cs_repair=$target/libcs_repair.rlib" -o "$target/run"
        "$target/run" > "$target/answers"
    done
    cmp stock/answers installed/answers
    test "$(grep -c '^optional ' stock/answers)" = 10
    test "$(grep -c '^attribute ' stock/answers)" = 108
    test "$(grep -c '^unit ' stock/answers)" = 70
    test "$(grep -c '^element ' stock/answers)" = 64
    echo "64 element lines matched"
    echo "70 numeric attribute results matched"
    echo "10 optional rewrites, 108 attribute ends matched"
)
