"""Cross-check generated inputs and disable each exported binding separately."""
from pathlib import Path
import json
import re
import shutil
import statistics
import sys


def compile_probe(run,dest,skip=False):
    entries=[]
    def inject(match):
        entries.append(match[2])
        if not skip:
            return match[0]
        return (match[1]+f"\n    if crate::SKIP.load(crate::Ordering::Relaxed)=={len(entries)}"
                " { return Ok(Default::default()); }"+match[3]
                +f"    if crate::SKIP.load(crate::Ordering::Relaxed)=={len(entries)}+crate::k::ENTRIES.len()"
                +" { return Ok(Default::default()); }\n    Ok(out_ret)\n}")
    lib=dest/"jobs.rs"
    src=re.sub(r"^(pub fn (ses_\w+)\([^\n]*\) -> Result<[^\n]*> \{)([\s\S]*?\n)    Ok\(out_ret\)\n\}",inject,lib.read_text(),flags=re.M)
    assert entries and len(entries)==lib.read_text().count("pub fn ses_")
    if skip:
        from adapter.install import handles,paint
        import os
        rust=Path(os.environ["RUST_TREE"],"session/src")
        adapter=handles((rust/"handles.rs").read_text())+paint((rust/"paint_requests.rs").read_text())
        calls=set(re.findall(r"k::(ses_\w+)",adapter))
        calls.add("ses_paint_publish")  # scalar interface retained by host_edits
        assert set(entries)==calls,(set(entries)-calls,calls-set(entries))
    lib.write_text(src+f"\npub const ENTRIES:&[&str]=&{json.dumps(entries)};\n")
    shutil.copyfile("oracle/probe.rs",dest/"probe.rs")
    run("rustc","--edition=2021","-O",dest/"probe.rs",f"-Lnative={dest}","-lstatic=jobs","-o",dest/"probe")
    return entries


def compare(run,dest):
    entries=compile_probe(run,dest,True)
    n=int(run(dest/"probe"))
    assert n==2_000_000
    payloads=int(run(dest/"probe","payloads","1000000"))
    assert payloads==1_000_000
    out=run(dest/"probe","skip").splitlines()
    assert out==entries*2
    print(n,"generated comparisons,",payloads,"payload checks,",len(out),"binding controls refused",flush=True)
    return dict(generated=n,payloads=payloads,seed="0x70b5",skipped_bindings_rejected=entries,replaced_bindings_rejected=entries)


def bench(run,dest):
    compile_probe(run,dest)
    pairs=[]
    for i in range(7):
        pair={}
        for arm in (("rust","k","control") if i%2==0 else ("k","rust","control")):
            side="rust" if arm=="control" else arm
            darwin=sys.platform=="darwin"
            p=run(shutil.which("time"),"-l" if darwin else "-v",dest/"probe",side,raw=True)
            elapsed,hits=map(int,p.stdout.split())
            pattern=r"(\d+)\s+maximum resident" if darwin else r"Maximum resident set size .*?:\s*(\d+)"
            pair[arm+"_ns"]=elapsed
            pair[arm+"_peak_bytes"]=int(re.search(pattern,p.stderr)[1])*(1 if darwin else 1024)
            assert pair.setdefault("valid",hits)==hits
        pairs.append(pair)
        print(pair,flush=True)
    def ratios(key):
        r=[p[key+"_ns"]/p["rust_ns"] for p in pairs]
        return [min(r),statistics.median(r),max(r)]
    return dict(workload="1,000,000 Unix host component validations over 16 paths",pairs=pairs,
                k_over_rust_min_median_max=ratios("k"),control_over_rust_min_median_max=ratios("control"))
