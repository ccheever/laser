"""Native kmutate driver. All implementation and vector inputs are local to the copy."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

if sys.argv[1]=="audit":
    modules = ["vendor/base/text", "vendor/base/radix", "types", "audit_text", "audit_source",
               "audit_typed", "audit_table", "audit_output", "unit_throughout",
               "oracle/audit_replay", "oracle/audit_edges"]
else:
    modules = ["types", "lib", "distribution", "seeded_float_sum", "wasm_runtime",
               "arithmetic", "distribution_tests", "oracle/replay", "oracle/edges"]
src = "\n".join(Path(m+".lsrk").read_text() for m in modules)
if sys.argv[1]=="audit":
    # Inject capacities into local arenas that have no caller-supplied limit.
    # Keep the fault from the current copy in each generated body.
    entry = Path("unit_throughout.lsrk").read_text()
    inventory = entry[entry.index("fn lu_uncovered("):entry.index("fn lu_gate(")]
    audit = entry[entry.index("fn lu_audit("):]
    for body, name, field in [(inventory, "inventory", "named"), (audit, "sites", "sites"),
                              (audit, "kept", "kept")]:
        body = re.sub(r"^fn lu_\w+", "fn lu_limited_"+name, body)
        # One LuText (two u32s) or one LuAuditSite (six u32s).
        capacity = 8 if field == "named" else 24
        body, n = re.subn(r"(var "+field+r": Arena\[\w+\]=arena_new\()0\)", rf"\g<1>{capacity})", body)
        assert n == 1
        src += "\n" + body
    src += Path("oracle/audit_limits.lsrk").read_text()
tests = re.findall(r"^fn (test_lu_\w+)\(", src, re.M)
assert tests
with tempfile.TemporaryDirectory() as tmp:
    out = Path(tmp)
    k = out/"sweep.lsrk"
    k.write_text(src.replace("fn test_lu_", "@export_abi\nfn test_lu_"))
    subprocess.run([os.environ["LASER"],"build",k,"--target=native64","--lean","--emit-abi",out],check=True)
    c = out/"main.c"
    calls = [f'if(laser_{t}(&ok) || !ok) return 1;' for t in tests]
    c.write_text('#include "sweep.c"\nint main(void){bool ok;\n'+"\n".join(calls)+'\nreturn 0;}\n')
    subprocess.run([os.getenv("CC","clang"),"-O0","-ffp-contract=off",c,"-lm","-o",out/"run"],check=True)
    subprocess.run([out/"run"],timeout=8,check=True)
