"""Prove which scratch adapter bindings the original hosting tests need."""
import json
import os
from pathlib import Path
import re
import subprocess


def check(tree,build):
    src=tree/"session/ses_bindings/lib.rs"
    original=src.read_text()
    trace=build/"calls.tsv"
    trace.write_text("")
    host=tree/"session/src/hosts.rs"
    body=host.read_text()
    installed=body+"".join((host.parent/"hosts"/name).read_text() for name in ("journal.rs","replay.rs"))
    names=set(re.findall(r"\bk::(\w+)\(",installed))
    projections={}
    for line in Path("oracle/projections.tsv").read_text().splitlines():
        name,*values=line.split("\t")
        assert name not in projections
        projections[name]=values
    assert names==projections.keys(),names^projections.keys()
    code=original
    for name,(guard,expected,wrong) in projections.items():
        prefix=code.index("pub fn "+name+"(")
        begin=code.index("{",prefix)+1
        end=code.index("    Ok(out_ret)",begin)
        result=code[code.index("Result<",prefix)+7:code.index(", LaserError>",prefix)]
        pre=f'\nif disabled("{name}") {{return Err(LaserError::ContractViolation);}}\n'
        if name=="ses_host_unregister":
            pre+='let used_last=ends[at as usize];let used_first=if at==0{0}else{ends[at as usize-1]};'
        # On a known call, substitute a wrong successful result. In the
        # second mutant a Rust answer hides that change from the caller.
        post=f"""
        if ({guard}) && armed("{name}") {{
            let answer:{result}={expected};
            assert_eq!(out_ret,answer,"bad projection {name}");
            out_ret={wrong};
            assert_ne!(answer,out_ret,"unchanged projection {name}");
            if std::env::var("HOST_MODE").as_deref()==Ok("rust") {{
                out_ret=answer;
            }}
            eprintln!("injected {name}");
        }}
        """
        code=code[:begin]+pre+code[begin:end]+post+code[end:]
    code=code.replace("pub mod ffi {","pub mod ffi {"+(build/"checkpoint.rs").read_text())
    code=code.replace("pub mod ffi {",'''pub mod ffi {
    fn armed(name:&str)->bool {
        use std::sync::atomic::{AtomicBool,Ordering};
        static USED:AtomicBool=AtomicBool::new(false);
        std::env::var("HOST_CHANGE").as_deref()==Ok(name) && !USED.swap(true,Ordering::Relaxed)
    }
    fn disabled(name:&'static str)->bool {
        use std::{cell::RefCell,collections::HashSet,io::Write,sync::atomic::{AtomicBool,Ordering}};
        static FIRED:AtomicBool=AtomicBool::new(false);
        thread_local! { static SEEN:RefCell<HashSet<&'static str>>=RefCell::new(HashSet::new()); }
        if !SEEN.with(|s|s.borrow_mut().insert(name)) { return false; }
        if let Ok(file)=std::env::var("HOST_CALLS") {
            if let Some(test)=std::thread::current().name().filter(|s|s.starts_with("hosts::")) {
                let mut f=std::fs::OpenOptions::new().append(true).open(file).unwrap();
                writeln!(f,"{test}\\t{name}").unwrap();
            }
        }
        if std::env::var("HOST_DISABLE").as_deref()==Ok(name) && !FIRED.swap(true,Ordering::Relaxed) {
            eprintln!("missing binding {name}");
            return true;
        }
        false
    }''')
    cmd=["cargo","test","--offline","--locked","--lib","-p","exact-session","--no-run","--message-format=json"]
    try:
        host.write_text(body+'\n#[cfg(test)] mod hosting_vectors {\n'+Path("oracle/harvest.rs").read_text().replace("held.first_secure_type","held.k_points.points.last().unwrap().first_secure.checked_sub(1)")+'\n}\n')
        src.write_text(code)
        p=subprocess.run(cmd,cwd=tree,text=True,capture_output=True)
        (build/"probe_build.log").write_text(p.stderr+p.stdout)
        p.check_returncode()
        entries=[json.loads(line) for line in p.stdout.splitlines()]
        binary,=[x["executable"] for x in entries if x.get("executable") and x["target"]["name"]=="exact_session"]
    finally:
        src.write_text(original)
        host.write_text(body)
    def test(filters,**env):
        return subprocess.run([binary,*filters,"--test-threads=1"],cwd=tree/"session",text=True,
                              env={**os.environ,"HOST_VECTORS":str(build/"probe.tsv"),**env},timeout=90,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    p=test(["hosts::"],HOST_CALLS=str(trace))
    (build/"probe_control.log").write_text(p.stdout)
    passed=set(re.findall(r"^test (hosts::\S+) \.\.\. ok$",p.stdout,re.M))
    failed=set(re.findall(r"^test (hosts::\S+) \.\.\. FAILED$",p.stdout,re.M))
    assert passed and "test result:" in p.stdout
    exercised={}
    by_case={}
    for row in trace.read_text().splitlines():
        case,binding=row.split("\t")
        if case in passed:
            exercised.setdefault(binding,case)
            by_case.setdefault(case,[]).append(binding)
    assert names==exercised.keys(),names-exercised.keys()
    refused={}
    rejected={}
    for binding,case in sorted(exercised.items()):
        result=test([case,"--exact"],HOST_DISABLE=binding)
        (build/("probe_"+binding+".log")).write_text(result.stdout)
        assert result.returncode and "missing binding "+binding in result.stdout and "ContractViolation" in result.stdout,(binding,case,result.stdout[-1200:])
        refused[binding]=case
        cases=[c for c in by_case if binding in by_case[c]]
        for witness in sorted(cases,key=lambda c:"hosting_vectors" not in c):
            args=[witness,"--exact","--nocapture"]
            poison=test(args,HOST_CHANGE=binding,HOST_MODE="poison")
            (build/("poison_"+binding+".log")).write_text(poison.stdout)
            assert "bad projection" not in poison.stdout and "unchanged projection" not in poison.stdout,(binding,witness,poison.stdout[-1000:])
            if not poison.returncode or "injected "+binding not in poison.stdout:
                continue
            substitute=test(args,HOST_CHANGE=binding,HOST_MODE="rust")
            (build/("rust_"+binding+".log")).write_text(substitute.stdout)
            assert not substitute.returncode and "injected "+binding in substitute.stdout,(binding,witness,substitute.stdout[-1000:])
            rejected[binding]=witness
            break
        print("refused",binding,rejected.get(binding,"NO WITNESS"),flush=True)
    assert names==rejected.keys(),names-rejected.keys()
    result=dict(command=" ".join(cmd),control="$TEST hosts:: --test-threads=1",passed=len(passed),
                failures=sorted(failed),negative="HOST_DISABLE=$BINDING $TEST $CASE --exact --test-threads=1",
                entries=len(names),skips_refused=len(refused),substitutions_refused=len(rejected),
                rust_substitutions_rejected=rejected,by_case=by_case,refused=refused,unobserved=sorted(names-refused.keys()))


    worker(binary,tree,build,result)
    return result


def worker(binary,tree,build,result):
    # The wait fixture sends Op::Wait to a resident on an unnamed thread.
    # Isolate the test in its own process to attribute that binding.
    case="hosts::tests::waiting_for_one_read_rechecks_earlier_waits_after_carrier_progress"
    name="ses_host_admit_wait"
    for binding in ("",name):
        p=subprocess.run([binary,case,"--exact","--test-threads=1"],cwd=tree/"session",text=True,
                         env={**os.environ,"HOST_DISABLE":binding},stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=75)
        (build/("probe_worker_"+binding+".log")).write_text(p.stdout)
        if binding:
            assert p.returncode and "missing binding "+binding in p.stdout and "ContractViolation" in p.stdout
        else:
            assert p.returncode==0 and "1 passed" in p.stdout
    result["worker"]={"case":case,"control":"passed","refused":name}
    result["by_case"].setdefault(case,[]).append(name)
    result["refused"][name]=case
    if name in result["unobserved"]:
        result["unobserved"].remove(name)


if __name__=="__main__":
    root=Path(os.environ["CARGO_TARGET_DIR"])
    result=check(root/"tree",root)
    (root/"bypass.json").write_text(json.dumps(result,indent=2)+"\n")
