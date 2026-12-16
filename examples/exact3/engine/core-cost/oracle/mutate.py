"""Run a focused three-arm replay on a mutated copy, including its transitive callees."""
from pathlib import Path
import re,sys,os,subprocess
def subset(name):
    files=Path("modules").read_text().split()
    impl=Path(name).read_text()
    funcs=re.findall(r'fn (cc_\w+)\(',impl)
    full='\n'.join(Path(p).read_text() for p in files)+'\n'+subprocess.check_output(['python3','oracle/replay.py'],text=True)
    full=re.sub(r'(?m)^from .*\n|^@export_abi\n','',full)
    entries={}
    for s in re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) )',full):
        m=re.match(r'(?:pub )?\w+ (\w+)',s)
        if m: entries[m[1]]=s
    def deps(want):
        done=set()
        while want-done:
            for n in list(want-done):
                done.add(n)
                want.update(set(re.findall(r'\b\w+\b',entries[n]))&entries.keys())
        return want
    tests={n for n in entries if n.startswith('test_cc_') and deps({n}).intersection(funcs)}
    assert tests, name
    need=deps(tests)
    return '\n'.join(s for n,s in entries.items() if n in need)
def digest(name):
    import hashlib
    return hashlib.sha256(Path(name).read_bytes()+b'\0'+'\n'.join(line for line in subset(name).splitlines() if line.strip() and not line.startswith('//')).encode()).hexdigest()

if __name__=="__main__":
    from parity import test
    p=Path(os.environ["TMPDIR"])/f"trial{os.getpid()}.lsrk"
    p.write_text(subset(sys.argv[1]))
    test(p)
