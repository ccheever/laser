"""Run the actual linked read adapter against the scripted Rust filesystem."""
from pathlib import Path
import json
import os
import subprocess
import read_policy_tests as tests


def check(work, abi, library):
    work.mkdir(parents=True,exist_ok=True)
    reference=work/"reference"
    reference.mkdir(exist_ok=True)
    assert tests.harvest(reference)==tests.vectors.read_text()
    here=Path(__file__).resolve().parent
    source=(here/"adapter/read_policy.rs").read_text()
    # Observe the bytes at the same boundary as the stock normal closure.
    marker="    buf.truncate(n as usize);\n    buf"
    assert source.count(marker)==1
    source=source.replace(marker,'''    buf.truncate(n as usize);
    record("normal",Path::new(std::ffi::OsStr::from_bytes(&buf)));
    buf''')
    (work/"read_original.rs").write_text(source)
    harness=(here/"read_policy_reference.rs").read_text()
    bridge='#[path='+json.dumps(str(abi.resolve()))+'] mod at_bridge;\n'
    (work/"linked_reads.rs").write_text(harness+bridge)
    exe=work/"linked_reads"
    subprocess.run(["rustc","--edition=2021","linked_reads.rs","-C","link-arg="+str(library.resolve()),"-o",exe],
                   cwd=work,check=True)
    counts={"read":0,"check":0,"keys":0}
    failed=0
    for line in tests.vectors.read_text().splitlines():
        mode,n,raw,events=json.loads(line)
        args=[bytes.fromhex(p) for p in raw]
        trace=subprocess.check_output([exe,mode,str(n),*args],cwd=work,text=True,timeout=30).splitlines()
        assert trace==events,(mode,n,raw,events,trace)
        counts[mode]+=1
        failed+=int(mode=="read" and bool(n))
    assert failed==5 and sum(counts.values())==len(list(tests.inputs()))
    controls=probe(work,source,library,reference/"read_policy_reference")
    return dict(**counts,read_failures=failed,controls=controls)


def probe(work,source,library,reference):
    # A valid but different first request omits the watch or incorrectly
    # accepts an unknown key. Keep this body out of the ordinary executable.
    for label,bad in (("read",2),("key",3)):
        start=source.index("crate::at_bridge::at_catalogue_"+label+"_step(")
        end=source.index(";",start)
        call=source[start:end]
        replace=f"""if phase==0 && std::env::var_os("AT_READ_SKIP_{label}").is_some() {{
                {bad}
            }} else {{
                let actual={call};
                if phase==0 && std::env::var_os("AT_READ_DISCARD_{label}").is_some() {{ {bad} }} else {{ actual }}
            }}"""
        source=source[:start]+replace+source[end:]
    (work/"read_probes.rs").write_text(source)
    harness=(work/"linked_reads.rs").read_text().replace('include!("read_original.rs")','include!("read_probes.rs")')
    (work/"probe_reads.rs").write_text(harness)
    exe=work/"probe_reads"
    subprocess.run(["rustc","--edition=2021","probe_reads.rs","-C","link-arg="+str(library.resolve()),"-o",exe],
                   cwd=work,check=True)
    controls={}
    for label,args in (("read",["read","0","/.cargo/config"]),("key",["keys","0","config"])):
        def run(binary,env):
            return subprocess.check_output([binary,*args],cwd=work,text=True,env=env,timeout=30).splitlines()
        expected=run(reference,os.environ)
        assert run(exe,os.environ)==expected
        for edit in ("SKIP","DISCARD"):
            name="AT_READ_"+edit+"_"+label
            env=dict(os.environ,**{name:"1"})
            observed=run(exe,env)
            assert run(reference,env)==expected
            if label=="read":assert expected[0].startswith("watch:") and observed==expected[1:]
            else:assert expected[-1].startswith("error:Cargo read configuration ") and observed==["ok:"]
            controls[name]={"expected":expected,"observed":observed}
    return controls
