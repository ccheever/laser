"""Small single-arm driver for kmutate. Always load sources in its copy."""
import re
from check import Path, work, source, suite, run, laser

def replay(prod, rows, groups):
    test=prod+Path("oracle/replay.lsrk").read_text()+"\n"
    test+=Path("oracle/arena.lsrk").read_text()+"\n"
    test+="\n".join(t for k,t in suite(rows) if k in groups)
    names=re.findall(r"pub fn (test_gd_\w+)\(",test)
    assert len(names)>1
    test+="\npub fn gd_replay() -> u32:\n\tfacets fuel\n"
    for j,name in enumerate(names):
        test+=f"\tif not {name}(): return {j+1}\n"
    path=work/"fault.lsrk"
    path.write_text(test+"\treturn 0\n")
    output=run(laser,"run",path,"--entry","gd_replay").strip()
    if output!="0":
        raise RuntimeError(output)

if __name__=="__main__":
    import sys
    if sys.argv[1]=="owner":
        from check import build_session, session_replay
        abi=work/"abi"
        build_session(source(),abi)
        session_replay(abi)
        sys.exit()
    groups=dict(math="unit share add expand", breadth="select track", lengths="track",
                table="track", stages="stage value spread", spread="spread", planned="plan spread")
    replay(source(),Path("oracle/vectors.tsv").read_text().splitlines(),groups[sys.argv[1]].split())
    if sys.argv[1]=="math":
        # Successful scalar answers cannot detect a weakened requires clause.
        from check import abi_replay, build
        abi_replay(build(source(),session=False))
