from check import *
import re

contracts=["receipt::named_contract","receipt::selection_contract","receipt::receipt_contract","receipt::projection_contract","receipt::history::history_contract"]
def controls(binary,dst):
    from named_generated import generated_controls
    generated=generated_controls()
    result=run([binary,"--exact",*contracts,"--test-threads=1"],dst/"loop")
    assert f"{len(contracts)} passed" in result
    entries=json.loads((work/"entries.json").read_text())
    assert entries and len(set(entries))==len(entries)
    def refuse(mode,names,tests):
        denied=[]
        for name in names:
            p=subprocess.run([binary,"--exact",*tests,"--test-threads=1"],cwd=dst/"loop",
                              env=dict(os.environ,**{mode:name}),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if p.returncode!=101 or "test result: FAILED" not in p.stdout:
                raise AssertionError((mode,name,p.stdout[-1200:]))
            if mode=="LO_RECEIPT_WRONG":
                assert "assertion `left == right` failed" in p.stdout and "named_contract" in p.stdout
            denied.append(name)
        return denied
    return dict(contracts=contracts,generated_controls=generated,entries=len(entries),bypasses_refused=refuse("LO_RECEIPT_SKIP",entries,contracts),
                discarded_refused=refuse("LO_RECEIPT_DISCARD",entries,contracts),
                wrong_answers_refused=refuse("LO_RECEIPT_WRONG",["plan","changed_readers","choose"],["receipt::named_contract"]),
                command="LO_RECEIPT_{SKIP,DISCARD}=$ENTRY receipt_suite --exact "+" ".join(contracts),
                replacement="LO_RECEIPT_WRONG=$ENTRY receipt_suite --exact receipt::named_contract")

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
    # Separate Cargo targets and fixture directories, two test threads
    # per binary. Retain the entire output and compare the exact case sets.
    from concurrent.futures import ThreadPoolExecutor
    runs=[]
    for label,args,where,env in [("stock",cargo,tree,environment(work,"stock")),
                                 ("adapter",[binary],dst/"loop",os.environ)]:
        cmd=args+filters+["--test-threads=2"]
        commands.append(" ".join(map(str,cmd)).replace(str(work),"$WORK"))
        print(commands[-1],flush=True)
        runs.append((label,cmd,where,env))
    def execute(spec):
        label,cmd,where,env=spec
        path=work/(label+"-originals.log")
        with path.open("w") as out:
            p=subprocess.run(cmd,cwd=where,env=env,stdout=out,text=True)
        log=path.read_text()
        print(label,log,flush=True)
        assert p.returncode in (0,101)
        return log
    with ThreadPoolExecutor(max_workers=2) as pool:
        return compare(*pool.map(execute,runs))
