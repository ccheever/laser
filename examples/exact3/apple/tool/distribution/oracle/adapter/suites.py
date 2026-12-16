import os, subprocess, re
from pathlib import Path

def suites(tree,work,label):
    env=dict(os.environ)
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    home=work/"home"
    home.mkdir(exist_ok=True)
    env.update(HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"))
    env["TMPDIR"]=env.get("DIST_SHORT_TMP", str(work.parent.parent))
    tests=[]
    for name,package,flags in [
        ("tool","exact-apple-tool",["--lib","--bin","exact-apple-tool","--test","sign_in","--test","delivery_simulator"]),
        ("mac","exact-macos",[])]:
        args=["cargo","test","--offline","--locked","--no-fail-fast","-p",package,*flags,"--","--test-threads=1"]
        path=work/f"{label}-{name}.log"
        with path.open("w") as f:
            proc=subprocess.run(args,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
        text=path.read_text()
        hits=re.findall(r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",text,re.M)
        if name=="tool" and len(hits)>=4:
            hits=hits[-4:] # nested cargo invocations from world emit their own summaries
        entry=dict(command=" ".join(args),status=proc.returncode,suites=len(hits),
                   failures=re.findall(r'^test (.*?) \.\.\. FAILED$',text,re.M))
        entry.update(zip(("passed","failed","ignored","filtered"),[sum(map(int,col)) for col in zip(*hits)]))
        if proc.returncode:
            entry["refusal"]=re.findall(r"Swift has \d+ lines, ceiling \d+",text)
            print(text[-1300:],flush=True)
        print(label,entry,flush=True)
        tests.append(entry)
    return tests
