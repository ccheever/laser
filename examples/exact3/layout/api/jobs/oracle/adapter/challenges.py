"""Challenge one binding at a time inside the Rust tests that use it."""
import json, os, re, subprocess
from pathlib import Path

def inventory(out):
    cases={}
    for suite in ("adapter","fixtures","exact-layout","exact-layout-columns"):
        for name,rows in json.loads((out/(suite+".json")).read_text()).items():
            for row in rows:
                exe,test=row.split("\t")
                if test and test!="main":
                    cases.setdefault(name,[]).append((suite,exe,test))
    return cases

def run(work,name,case,occurrence,mode,value=0,answer=""):
    suite,exe,test=case
    env=dict(os.environ,LA_JOBS_CHALLENGE=name,LA_JOBS_MODE=mode,LA_JOBS_VALUE=str(value),
             LA_JOBS_OCCURRENCE=str(occurrence),LA_JOBS_ANSWER=answer)
    if suite=="fixtures": env["LA_JOBS_FIXTURES"]="1"
    crate="columns" if suite=="exact-layout-columns" else "api"
    cmd=[exe,"--exact",test,"--include-ignored","--nocapture","--test-threads=1"]
    p=subprocess.run(cmd,cwd=work/"layout"/crate,env=env,capture_output=True,text=True,timeout=60)
    if "JOB-ENTER "+name not in p.stderr: return None
    site,=re.findall(r"JOB-ENTER "+name+r" (\S+)",p.stderr)
    calls=re.findall(r"JOB-RETURN "+name+r" (.*)",p.stderr)
    assert len(calls)==int(mode!="skip"),(name,mode,calls,p.stderr[:300])
    if mode=="mask":
        poisoned,=re.findall(r"JOB-MASK (.*)",p.stderr)
        assert poisoned!=answer,(name,poisoned,answer)
    trace=re.findall(r"JOB-NEXT (\w+ \d+)",p.stderr)
    if p.returncode==0 and "1 passed;" in p.stdout: result="pass"
    elif p.returncode==101 and "1 failed;" in p.stdout and "panicked at" in p.stderr: result="failure"
    else: return None
    return result,trace,calls[0] if calls else "",site

def changed(baseline,result):
    if not result: return None
    if result[0]=="failure": return "Rust test failure"
    before,after=baseline[1],result[1]
    if before!=after:
        i=next((i for i,(a,b) in enumerate(zip(before,after)) if a!=b),min(len(before),len(after)))
        a,b=(stream+["end"] for stream in (before,after))
        left,right=a[i].split()[0],b[i].split()[0]
        if left==right: return f"input change at {left} (call {i+1})"
        return f"call {i+1} changed from {left} to {right}"
    return None


def verify(work,out,names):
    import csv
    cases=inventory(out)
    with Path(__file__).with_name("routes.tsv").open() as f:
        rows=list(csv.reader(f,delimiter="\t"))
    assert len(rows)==len(names) and {r[0] for r in rows}==names==set(cases)
    # Challenge the actual unmodified write cases as well as the generic
    # 65-edit probe. A change of downstream inputs alone is insufficient here.
    write_cases=[
        ("la_jobs_capture","fixtures","two_tree_stores_answer_the_same_documents_and_charge_the_same_work","1","2","0"),
        ("la_jobs_take_capture","fixtures","nested_questions_propagate_estimates_and_replay_the_final_child_proof","1","0","1"),
        ("la_jobs_capture","fixtures","a_write_at_each_checkpoint_restarts_to_the_same_final_tree","1","0","1"),
        ("la_jobs_take_capture","fixtures","two_cancellations_hold_writes_only_during_solver_work","1","0","1"),
    ]
    from witness import sites
    installed=sites(work/"layout/api/src")
    observed={name:set() for name in names}
    for label in ("adapter","fixtures","exact-layout","exact-layout-columns"):
        for name,hits in json.loads((out/(label+"-sites.json")).read_text()).items():
            observed[name].update(row.split("\t")[2] for row in hits)
    for name in names:
        assert observed[name] and observed[name]<=installed[name], (name,observed[name],installed[name])
    with Path(__file__).with_name("other-sites.tsv").open() as f:
        other=list(csv.reader(f,delimiter="\t"))
    # The paired library probes have already run on the untouched Rust
    # bodies. Match every additional witness to the same stock test too.
    from workspace import OUT, suite
    control=OUT/"jobs_control"
    for package in ("exact-layout","exact-layout-columns"):
        tests=sorted({test for _,role,test,*_ in rows+write_cases+other if role==package or
                      (role=="fixtures" and package=="exact-layout")})
        if not tests: continue
        label="witness-"+package
        rust=suite(control,package,"--tests","--","--exact","--include-ignored",*tests,label=label)
        log=(OUT/(control.name+"-"+label+".log")).read_text()
        assert rust["passed"]==len(tests) and all("test "+t+" ... ok" in log for t in tests)
    report={}
    for name,role,test,n,v,answer in rows+write_cases+other:
        case,=[c for c in cases[name] if c[0]==role and c[2]==test]
        def invoke(mode):
            result=run(work,name,case,int(n),mode,v,answer)
            assert result is not None, (name,test,mode,"missing invocation or invalid test run")
            if mode!="skip": assert result[2]==answer,(name,mode,result[2],answer)
            return result
        base=invoke("clean")
        assert base[0]=="pass",(name,test,base[0])
        # Only results observed by the actual caller count. A K call that
        # merely succeeds and gets logged will fail this sensitivity test.
        def same_site(mode):
            result=invoke(mode)
            assert result[3]==base[3] and base[3] in observed[name],(name,test,mode,base[3],result[3])
            return result
        skip=changed(base,same_site("skip"))
        discard=changed(base,same_site("discard"))
        assert skip and discard,(name,test,skip,discard)
        # Simulate Rust hiding the challenged value after K has returned.
        # The same sensitivity requirement must reject that adapter.
        masked=same_site("mask")
        refused=not changed(base,masked)
        assert masked==base and refused,(name,test,"unstable control")
        outcome=dict(site=base[3],suite=role,test=test,occurrence=int(n),skip=skip,discard=discard,
                          substitution="Rust cache rule" if name=="la_jobs_cache" else "recorded reply",
                          substitution_refused=refused)
        if [name,role,test,n,v,answer] in other:
            main=report[name]
            assert base[3]!=main["site"] and all(x["site"]!=base[3] for x in main.get("other_sites",[])),(name,test,base[3])
            main.setdefault("other_sites",[]).append(outcome)
        elif name in report:
            assert skip==discard=="Rust test failure", (name,test,skip,discard)
            report[name].setdefault("write_cases",[]).append(outcome)
        else:
            outcome.update(installed_sites=sorted(installed[name]),observed_sites=sorted(observed[name]))
            report[name]=outcome
    for name,control in report.items():
        challenged={control["site"],*(item["site"] for item in control.get("other_sites",[]))}
        assert challenged==observed[name]==installed[name],(name,challenged,observed[name],installed[name])
    print("Adapter controls",len(report),"skips, discarded replies and masked substitutions refused")
    return report
