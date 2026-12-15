# Replay the same private probes on the installed parser after integration.
(
    set -euo pipefail
    source "$src/oracle/compile.sh"
    mkdir match_probe
    cp -R work/contract/syntax/src match_probe/lib
    cd match_probe
    python3 -B - "$group_src/oracle" <<'PY'
from pathlib import Path
import sys
root=Path(sys.argv[1])
def function(file, signature):
    text=(root/file).read_text()
    start=text.index(signature)
    return text[start:text.index("\n}", start)+2]+"\n"
capture=function("parser_expose.rs","pub fn match_capture(")
assert capture.count("blocks::CstSink::default()")==1
with Path("lib/parser.rs").open("a") as out:
    out.write("\n/// Capture option and enum arms from the installed parser.\n"+capture.replace("blocks::CstSink::default()","blocks::CstSink::with_tokens(&p.tokens)"))
with Path("driver.rs").open("w") as out:
    out.write("use cs_capture::parser;\n")
    for name in ("put","text","arg_span","matches"):
        out.write(function("control.rs","fn "+name+"("))
    out.write("fn main() { matches() }\n")
PY
    motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' -print | sort | head -1)
    rustc --edition 2024 -C panic=abort --crate-name cs_capture --crate-type rlib \
        lib/lib.rs "${deps[@]}" --extern "exact_motion=$motion" -L "$here" \
        --extern "syntax_ffi=$here/libsyntax_ffi.rlib" -o libcs_capture.rlib
    rustc --edition 2024 -C panic=abort driver.rs "${deps[@]}" -L "$here" \
        --extern cs_capture=libcs_capture.rlib -o driver
    ./driver
    cmp ../matches.bin matches.bin
)
