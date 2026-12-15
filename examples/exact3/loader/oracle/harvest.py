"""Instrument call sites in temporary copies. Restore every file before integration."""
import os, re, subprocess, shutil, hashlib, sys, json
from pathlib import Path
from tree import stub
w=Path(os.environ["TMPDIR"])/sys.argv[1]
src=w/"loader/src"
logs=w/"trace"
if logs.exists():shutil.rmtree(logs)
logs.mkdir()
saved={}
def update(p,s):
    saved.setdefault(p,p.read_bytes())
    p.write_text(s)
try:
    if sys.argv[1]=="integrated":
        from runtime import instrument, functions, observe_sites
        declared = instrument(w.parent)
        assert declared==set().union(*functions().values())
        entries=w/"entries.log"
        entries.write_text("")
        os.environ["LOADER_ENTRIES"]=str(entries)
        sites=w/"sites.log"
        sites.write_text("")
        os.environ["LOADER_SITES"]=str(sites)
        assert observe_sites(src,update)==Path("oracle/sites.txt").read_text().splitlines()
        update(src/"lib.rs",(src/"lib.rs").read_text()+'\n#[allow(unsafe_code)] mod probe {\n'+Path('oracle/probe.rs').read_text()+'\n}\n')
        build=w/"loader/build.rs"
        update(build,build.read_text().replace("static=","static=observed_").replace("/libprovider.a","/libobserved_provider.a").replace("/libloader.a","/libobserved_loader.a").replace("/liblaunch.a","/libobserved_launch.a"))
    update(src/"lib.rs",(src/"lib.rs").read_text()+"\npub mod observe {\n"+Path("oracle/observe.rs").read_text()+"\n}\n")
    for p in [*src.glob("*tests.rs"),*(w/"loader/tests").glob("*.rs"),src/"launch.rs",src/"exls.rs"]:
        s=p.read_text()
        prefix=""
        if p in [src/"launch.rs",src/"exls.rs"]:
            i=s.index("mod tests {")
            prefix,s=s[:i],s[i:]
            s=re.sub(r'(?<![.:\w])(requests|encode_for_plan|encode|decode|is_allowed_url|sha256_bytes)\(',r'crate::observe::\1(',s)
        s=s.replace("launch::resolve","observe::resolve")
        s=re.sub(r'\.(pump|complete|settle|release)\(',r'.trace_\1(',s)
        s=re.sub(r'\b((?:noop_)?loaded)\s*\.(deliver|forget_turns)\(',r'\1.trace_\2(',s)
        for owner in ("Faults","Loader","Loaded"):
            s=s.replace(owner+"::new(",owner+"::trace_new(")
        name="crate" if p.parent==src else "exact_loader"
        s=re.sub(r'(#\[test\](?:\s*#\[[^\]]+\])*\s*fn \w+\(\)[^{]*\{)',r'\1 '+name+'::observe::record("case");',s)
        update(p,prefix+s)
    subprocess.run(["cargo","test","--offline","--locked","-j","1","-p","exact-loader","--","--include-ignored","--test-threads=2"],cwd=w,env=dict(os.environ,LOADER_TRACE=str(logs)),check=True)
    examples=w/"loader/examples"
    examples.mkdir(exist_ok=True)
    stub(examples)
    (examples/"refusals.rs").write_bytes(Path("oracle/refusals.rs").read_bytes())
    answers=subprocess.check_output(["cargo","run","--offline","--locked","-j","1","-p","exact-loader","--example","refusals"],cwd=w)
    (w/"refusals.log").write_bytes(answers)
    records={p.name:[p.read_bytes().count(b"\n")-1,hashlib.sha256(p.read_bytes()).hexdigest()] for p in sorted(logs.iterdir())}
    print(len(records),"cases",sum(x[0] for x in records.values()),"events")
    (w/"trace.json").write_text(json.dumps(records,indent=2)+"\n")
finally:
    for p,original in saved.items():p.write_bytes(original)
