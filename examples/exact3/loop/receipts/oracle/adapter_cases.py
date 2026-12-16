from check import *
import re

contracts=["receipt::selection_contract","receipt::receipt_contract","receipt::projection_contract","receipt::history::history_contract"]
def controls(binary,dst):
    result=run([binary,"--exact",*contracts,"--test-threads=1"],dst/"loop")
    assert f"{len(contracts)} passed" in result
    entries=json.loads((work/"entries.json").read_text())
    assert entries and len(set(entries))==len(entries)
    denied=[]
    for name in entries:
        p=subprocess.run([binary,"--exact",*contracts,"--test-threads=1"],cwd=dst/"loop",
                          env=dict(os.environ,LO_RECEIPT_SKIP=name),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if p.returncode==0 or "test result: FAILED" not in p.stdout:
            raise AssertionError((name,p.stdout[-1200:]))
        denied.append(name)
    return dict(contracts=contracts,bypasses_refused=denied,command="LO_RECEIPT_SKIP=$ENTRY receipt_suite --exact "+" ".join(contracts))

def expected():
    result=set()
    for name in ["controls","receipts","receipt_audit","key_compatibility"]:
        path=tree/f"loop/src/tests/{name}.rs"
        prefix={"receipt_audit":"hourly::receipt_audit","key_compatibility":"receipt::tests"}.get(name,"tests::"+name)
        names=re.findall(r"^#\[test\]\n(?:#\[.*?\]\n)*fn (\w+)\(",path.read_text(),re.M)
        assert len(names)==path.read_text().splitlines().count("#[test]") and names
        result.update(prefix+"::"+n for n in names)
    return result

def tally(output):
    cases=dict(re.findall(r"^test ([\w:]+) \.\.\. (ok|FAILED)$",output,re.M))
    counts=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored",output)
    assert counts and sum(int(a)+int(b) for a,b,_ in counts)==len(cases) and all(int(c)==0 for _,_,c in counts)
    assert set(cases)==expected(),set(cases)^expected()
    return cases

def compare(stock,adapter):
    a,b=tally(stock),tally(adapter)
    assert a.keys()==b.keys()
    failed=sorted(n for n,v in a.items() if v=="FAILED")
    extra=sorted(n for n,v in b.items() if v=="FAILED")
    return dict(stock_passed=len(a)-len(failed),adapter_passed=len(b)-len(extra),stock_failures=failed,adapter_failures=extra,
                regressions=sorted(set(extra)-set(failed)),cases=sorted(a))
if __name__=="__main__":
    print(controls(work/"receipt_suite",work/"adapter"))

def originals(binary,dst):
    from integrate import filters
    for name in ["controls","receipts","receipt_audit","key_compatibility"]:
        src=Path("loop/src/tests")/(name+".rs")
        assert (dst/src).read_bytes()==(tree/src).read_bytes()
    logs=[]
    for args,where,env in [(cargo,tree,environment(work,"stock")),([binary],dst/"loop",os.environ)]:
        cmd=args+filters+["--test-threads=1"]
        commands.append(" ".join(map(str,cmd)).replace(str(work),"$WORK"))
        print(commands[-1],flush=True)
        p=subprocess.run(cmd,cwd=where,env=env,stdout=subprocess.PIPE,text=True)
        print(p.stdout,flush=True)
        assert p.returncode in (0,101)
        logs.append(p.stdout)
    return compare(*logs)
