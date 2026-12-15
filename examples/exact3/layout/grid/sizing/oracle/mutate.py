"""Rejoin the copy supplied by kmutate, then test committed answers."""
from pathlib import Path
import re, shutil, subprocess, sys
from check import laser, source, work, replay, trace_suite, owner_tests

def kernel():
    raw=Path("oracle/fractional.tsv").read_text()
    axes=Path("oracle/traces.tsv").read_text()
    suite="\n".join(replay(raw))+"\n"+"\n".join(trace_suite(axes))+Path("oracle/private.lsrk").read_text()
    tests=re.findall(r"pub fn (test_gd_sz_\w+)\(\) -> (bool|u32):",suite)
    assert len(tests)>=76
    prefix=Path("oracle/fixture.lsrk").read_text()+Path("oracle/replay.lsrk").read_text()
    src=work/"kernel.lsrk"
    src.write_text(source()+prefix+suite.replace("pub fn test_", "@export_abi\npub fn test_"))
    subprocess.run([laser,"build",src,"--lean","--emit-abi",work/"abi"],check=True)
    # Native replay only for fault discovery. The main check tests all three arms.
    main=['#include "abi/kernel.c"', 'int main(void) { bool b; uint32_t n;']
    for name,ty in tests:
        out,wrong=("b","!b") if ty=="bool" else ("n","n!=0")
        main.append(f'if (laser_{name}(&{out}) || {wrong}) return 1;')
    main.append("return 0; }")
    (work/"main.c").write_text("\n".join(main))
    subprocess.run(["clang","-O0","-std=c11","-ffp-contract=off","-fno-strict-aliasing",work/"main.c","-lm","-o",work/"run"],check=True)
    subprocess.run([work/"run"],check=True,timeout=10)

def owner():
    src=work/"sizing.lsrk"
    abi=work/"abi"
    src.write_text(source()+Path("owner.lsrk").read_text())
    subprocess.run([laser,"build",src,"--owner","GdSizing","--lean",
                    "--emit-abi",abi,"--static-lib",abi/"libgd.a"],check=True)
    owner_tests(abi)

if __name__=="__main__":
    try:
        if sys.argv[1:]==["owner"]:
            owner()
        elif not sys.argv[1:]:
            kernel()
        else:
            raise SystemExit("usage: python3 oracle/mutate.py [owner]")
    finally:
        shutil.rmtree(work)
