"""Compile one isolated example in the stock tree. Skip one call or replace its answer after execution."""
from pathlib import Path
import json
import re
import shutil
from adapter.install import overlays


def probe(cargo,run,tree,target,dest,count=1_000_000):
    examples=tree/"session/examples"
    files=overlays(tree)
    for name,s in files.items():
        s=s.replace("use ses_bindings as k;", "use crate::ses_bindings as k;")
        s=s.replace("#[cfg(test)]\n    pub(crate) fn probe", "pub(crate) fn probe")
        if name=="request_json.rs":
            s=s.replace("mod packet {","pub(crate) mod packet {").replace("pub(super) fn pack(","pub(crate) fn pack(")
        (examples/name).write_text(s)
    used=set(re.findall(r"k::(ses_\w+)","\n".join(files.values())))
    required=set(Path("oracle/entries.txt").read_text().split())
    assert used==required,sorted(used^required)
    entries=[]
    def inject(match):
        name=match[2]
        if name not in used:
            return match[0]
        entries.append(name)
        i=len(entries)
        assert match[3].count("Ok(out_ret)")==1,name
        skip=f"\n    if crate::SKIP.load(crate::Ordering::SeqCst)=={i} {{ return Ok(Default::default()); }}"
        replace=f"crate::USED.fetch_or(1usize << {i-1}, crate::Ordering::SeqCst);\n    if crate::REPLACE.load(crate::Ordering::SeqCst)=={i} {{ return Ok(Default::default()); }}\n    Ok(out_ret)"
        return match[1]+skip+match[3].replace("Ok(out_ret)",replace)
    lib=re.sub(r"^(pub fn (ses_\w+)\([^\n]*\) -> Result<[^\n]+> \{)(.*?^\})",inject,
               (dest/"session.rs").read_text(),flags=re.M|re.S)
    assert set(entries)==used and entries
    lib+=f"\npub const ENTRIES:&[&str]=&{json.dumps(entries)};\n"
    assert len(entries)<64
    lib+="pub fn challenge() {\n"+"".join(f"    crate::stock_control::<{i}>();\n" for i in range(len(entries)))+"}\n"
    (examples/"ses_bindings.rs").write_text(lib)
    shutil.copyfile("oracle/skip.rs",examples/"ses_skip.rs")
    shutil.copyfile("oracle/vectors.jsonl",examples/"ses_vectors.jsonl")
    cargo("rustc","-p","exact-session","--example","ses_skip","--","-Copt-level=3",f"-Lnative={dest}","-lstatic=session")
    out=run(target/"debug/examples/ses_skip",str(count)).stdout.splitlines()
    n,miss,refused,admitted,reused=map(int,out.pop(0).split())
    assert n==count and miss+refused+admitted==2*n and min(miss,refused,admitted,reused)>0
    faults=dict(tables=n,miss=miss,refused=refused,admitted=admitted,reused=reused)
    print("generated faults",faults,flush=True)
    raw,finite,nonfinite=map(int,out.pop(0).split())
    assert raw==n and finite+nonfinite==raw and nonfinite>0
    floats=dict(raw=raw,finite=finite,nonfinite=nonfinite)
    print("binary64 bits and public numbers",floats,flush=True)
    assert out==entries*3
    for name in [*files,"ses_skip.rs","ses_bindings.rs","ses_vectors.jsonl"]:
        (examples/name).unlink()
    print(len(entries),"skips and",len(entries),"replaced answers refused",flush=True)
    print(len(entries),"stock substitutions refused",flush=True)
    return out[:len(entries)],out[len(entries):2*len(entries)],out[2*len(entries):],faults,floats
