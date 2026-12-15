"""Cross-check generated inputs and disable each exported binding separately."""
from pathlib import Path
import json
import re
import shutil


def compile_probe(run,dest,skip=False):
    entries=[]
    def inject(match):
        entries.append(match[1])
        if not skip:
            return match[0]
        return (match[0]+f"\n    if crate::SKIP.load(crate::Ordering::Relaxed)=={len(entries)}"
                " { return Ok(Default::default()); }")
    lib=dest/"jobs.rs"
    src=re.sub(r"^pub fn (ses_\w+)\(.*?\) -> Result<.*?> \{",inject,lib.read_text(),flags=re.M)
    assert len(entries)==15
    lib.write_text(src+f"\npub const ENTRIES:&[&str]=&{json.dumps(entries)};\n")
    shutil.copyfile("oracle/probe.rs",dest/"probe.rs")
    run("rustc","--edition=2021","-O",dest/"probe.rs",f"-Lnative={dest}","-lstatic=jobs","-o",dest/"probe")
    return entries


def compare(run,dest):
    entries=compile_probe(run,dest,True)
    n=int(run(dest/"probe"))
    assert n==1_000_000
    out=run(dest/"probe","skip").splitlines()
    assert out==entries
    print(n,"generated comparisons,",len(out),"omitted bindings refused",flush=True)
    return dict(generated=n,seed="0x70b5",skipped_bindings_rejected=out)


def bench(run,dest):
    compile_probe(run,dest)
    pairs=[]
    for i in range(7):
        pair={}
        for arm in (("rust","k") if i%2==0 else ("k","rust")):
            peak=dest/"rss"
            elapsed,hits=map(int,run(shutil.which("time"),"-o",peak,"-f","%M",dest/"probe",arm).split())
            pair[arm+"_ns"]=elapsed
            pair[arm+"_peak_kib"]=int(peak.read_text())
            assert pair.setdefault("valid",hits)==hits
        pairs.append(pair)
        print(pair,flush=True)
    return dict(workload="1,000,000 Unix host component validations over 16 paths",pairs=pairs)
