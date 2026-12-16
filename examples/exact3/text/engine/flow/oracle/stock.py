"""Compile an independent return selector per binding over a shared Rust driver."""
import json
import platform
import re
import check as q


def hook(i,name,ty,expression):
    # Signed returns are extended before crossing the selector boundary.
    encode="result as u64"
    decode="word as "+ty
    mask="1"
    if ty=="bool":
        decode="word!=0"
    if ty in ("TeItemKind","TeSpan"):
        a,b=("tag","payload") if ty=="TeItemKind" else ("start","count")
        encode=f"(result.{a} as u64)|((result.{b} as u64)<<32)"
        decode=f"{ty} {{{a}:word as u32,{b}:(word>>32) as u32}}"
    if name in ("te_flow_plain_page","te_flow_edge_range"):
        mask="1<<32"
    return f"""let result=({expression})?;
        let word=crate::substitute({i},{encode},{mask});
        Ok({decode})"""


def build(names,types,opts):
    source=(q.oracle/"witness.rs").read_text()
    cells=[n for n in names if n.startswith("te_cell_")]
    source=source.replace("CELL_WORDS","\n".join(
        f'"{n}"=>first.{n[8:]}() as u64,' for n in cells))
    source=source.replace("CELL_CHECKS","\n".join(
        f'assert_eq!(first.{n[8:]}(),second.{n[8:]}());' for n in cells))
    source=source.replace("STATUS_WORDS","|".join(
        json.dumps(n) for n in names if "." in n and types[n]=="bool"))
    header=(q.oracle/"generated.rs").read_text().split("fn step(")[0]
    source=header+"\nconst NAMES:&[&str]=&"+json.dumps(["none",*names])+";\n"+source
    source+="""
#[no_mangle]
pub extern "C" fn probe(choose:extern "C" fn(i32,u64,u64)->u64) {
    std::panic::set_hook(Box::new(|err| {
        eprintln!("comparison refused: {err}");
        std::process::exit(86);
    }));
    witness(choose);
}
"""
    (q.scratch/"witness.rs").write_text(source)
    mac=platform.system()=="Darwin"
    library="libwitness.dylib" if mac else "libwitness.so"
    q.run(*opts,"--crate-type=cdylib","witness.rs","-o",library)
    refused=[]
    for i,name in enumerate(["none",*names]):
        # Build one executable per entry. The unmodified selector always
        # passes the challenge on. A fallback masks it with the stock word.
        q.run("clang","-O2","-DENTRY="+str(i),q.oracle/"choose.c","-L.","-lwitness",
              "-Wl,-rpath,"+str(q.scratch),"-o","choice")
        if not i:
            q.run("./choice",0,0,0)
            for j,entry in enumerate(names,1):
                trial=q.run("./choice",0,0,j,probe=True)
                if not (trial.returncode==86 and f"chosen {j} " in trial.stdout
                        and "comparison refused:" in trial.stdout):
                    raise RuntimeError(f"challenge missed {entry}: {trial.stdout[-600:]}")
        else:
            trial=q.run("./choice",0,0,i,probe=True)
            words=re.search(rf"reached {i} (\d+) (\d+)\nchosen {i} (\d+)",trial.stdout)
            if trial.returncode or not words or len(set(words.groups()))!=1:
                raise RuntimeError(f"fallback did not restore {name}: {trial.stdout[-600:]}")
            # A control that accepts a deliberately changed return would
            # fail the gate above. Here that failure is required.
            refused.append(i)
    assert len(refused)==len(names)
    return refused
