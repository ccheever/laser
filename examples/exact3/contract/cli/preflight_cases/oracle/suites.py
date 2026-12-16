import os, re
from check import src, work, run

def names(rust):
    tests=rust/"contract/cli/tests"
    cases={}
    for file, prefix in [("preflight.rs",""),("preflight/regressions.rs","regressions::"),
                         ("it/miswiring.rs","miswiring::"),("it/refusal_remedies.rs","refusal_remedies::")]:
        cases[file]=[prefix+n for n in re.findall(r'#\[test\]\s+fn (\w+)\(', (tests/file).read_text())]
    return cases

def outcomes(log):
    found=re.findall(r"^test (\S+) \.\.\. (ok|FAILED|ignored)",log,re.M)
    counts=re.findall(r'test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored',log)
    assert counts and len(found)==sum(sum(map(int,row)) for row in counts),log[-400:]
    return dict(found)

def suite(tree, name):
    cases=names(tree)
    selected=sorted(n for row in cases.values() for n in row)
    (work/"cases.args").write_text("\n".join(selected)+"\n")
    cmd=["cargo","test","--offline","--locked","--no-fail-fast"]
    result=run(*cmd,"-p","contract","--test","it","--test","preflight","--",
               "--test-threads=2","--exact",*selected,cwd=tree,log=name+".log",allow=(101,))
    tests=outcomes(result)
    assert sorted(tests)==selected
    dependent=run(*cmd,"-p","exact-agent-mcp","--","--test-threads=2",cwd=tree,log=name+"-mcp.log")
    other=outcomes(dependent)
    assert other and all(v=="ok" for v in other.values())
    print(name,len(tests), "failed", [k for k,v in tests.items() if v=="FAILED"],"dependent",len(other))
    return tests,other

def adapt(tree):
    os.environ.update(PF_BUILD=str(work),RUSTDOCFLAGS="-L dependency="+str(work),RUSTC_WRAPPER=str(src/"oracle/adapter/compiler.py"),
                      EXACT_ROOT=str(tree),CARGO_TARGET_DIR=str(work/"integrated"))

if __name__=="__main__":
    tree=work/"work"
    adapt(tree)
    suite(tree,"adapted")
