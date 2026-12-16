"""Measure production function entries in a separate native replay build."""
import re
from pathlib import Path
import run_tree as tree


def measure():
    owned={}
    files=tree.production()
    codecs=sorted(str(p) for p in Path("oracle/adapter").glob("*.lsrk"))
    for name in files+codecs:
        for fn in re.findall(r"^(?:pub )?fn (\w+)\(",tree.implementation_file(tree.here/name),re.M):
            assert fn not in owned
            owned[fn]=name
    hits=set()
    for suite in ["replay","limits"]:
        work=tree.out/("reach-"+suite)
        work.mkdir(exist_ok=True)
        tree.stage(work)
        src=(tree.out/(suite+".lsrk")).read_text()
        assert src.startswith(tree.implementation())
        cases=re.findall(r"^pub fn (test_la_\w+)\(\) -> (bool|u32):",src,re.M)
        assert len(cases)==src.count("pub fn test_")
        driver="\n@export_abi\npub fn la_tree_replay(which: u32) -> bool:\n\tfacets fuel\n"
        for i,(fn,typ) in enumerate(cases):
            suffix="==0" if typ=="u32" else ""
            driver+=f"\tif which=={i}: return {fn}(){suffix}\n"
        (work/"calls.lsrk").write_text(src+driver+"\treturn false\n")
        tree.run(tree.laser,"build","calls.lsrk","--target=native64","--release","--lean",
                 "--static-lib","libcalls.a","--emit-abi",".",cwd=work)
        def record(match):
            fn=match[1]
            if fn not in owned: return match[0]
            return match[0]+f'\n    static int seen; if (!seen) {{ seen=1; puts("{fn}"); }}'
        c=(work/"calls.c").read_text()
        c=re.sub(r"(?m)^(?:static )?uint32_t laser_(\w+)\([^\n]*\) \{$",record,c)
        main=f"""
int main(void) {{
    for (uint32_t i=0; i<{len(cases)}; ++i) {{
        bool ok=false;
        if (laser_la_tree_replay(i,&ok) || !ok) return 1;
    }}
    return 0;
}}
"""
        (work/"observed.c").write_text("#include <stdio.h>\n"+c+main)
        tree.run("clang","-std=c11","-O0","-fno-strict-aliasing","-ffp-contract=off","-fno-fast-math",
                 "observed.c",*(Path(f).stem+".c" for f in tree.siblings()),"-lm","-o","observed",cwd=work)
        hits.update(tree.run("./observed",cwd=work).splitlines())
        assert hits<=owned.keys()
    rows=["source\tfunction\treplay_entered"]
    rows.extend(f"{file}\t{name}\t{int(name in hits)}" for name,file in owned.items())
    (tree.out/"reach.tsv").write_text("\n".join(rows)+"\n")
    print(len(hits),"of",len(owned),"functions entered. Absent from direct replay",sorted(owned.keys()-hits))
    return dict(entered=len(hits),functions=len(owned),absent=sorted(owned.keys()-hits),
                production=sum(file in files for file in owned.values()),
                adapter=sum(file in codecs for file in owned.values()))


if __name__=="__main__":
    measure()
