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
    pattern=r"pub fn (ses_host_\w+)\([^\n]*\{"
    names=set(re.findall(pattern,original))
    assert names

    def instrument(m):
        return m[0]+f'\nif disabled("{m[1]}") {{return Err(LaserError::ContractViolation);}}\n'

    # Only the first call fails. Leave cleanup available while unwinding.
    code=re.sub(pattern,instrument,original)
    code=code.replace("pub mod ffi {",'''pub mod ffi {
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
        src.write_text(code)
        p=subprocess.run(cmd,cwd=tree,text=True,capture_output=True)
        (build/"probe_build.log").write_text(p.stderr+p.stdout)
        p.check_returncode()
        entries=[json.loads(line) for line in p.stdout.splitlines()]
        binary,=[x["executable"] for x in entries if x.get("executable") and x["target"]["name"]=="exact_session"]
    finally:
        src.write_text(original)
    def test(filters,**env):
        return subprocess.run([binary,*filters,"--test-threads=1"],cwd=tree/"session",text=True,
                              env={**os.environ,**env},stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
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
    assert {"ses_host_append","ses_host_replayed","ses_host_candidate","ses_host_locate"}<=exercised.keys()
    refused={}
    for binding,case in sorted(exercised.items()):
        result=test([case,"--exact"],HOST_DISABLE=binding)
        (build/("probe_"+binding+".log")).write_text(result.stdout)
        assert result.returncode and "missing binding "+binding in result.stdout and "ContractViolation" in result.stdout,(binding,case,result.stdout[-1200:])
        refused[binding]=case
        print("refused",binding,case,flush=True)
    result=dict(command=" ".join(cmd),control="$TEST hosts:: --test-threads=1",passed=len(passed),
                failures=sorted(failed),negative="HOST_DISABLE=$BINDING $TEST $CASE --exact --test-threads=1",
                by_case=by_case,refused=refused,unobserved=sorted(names-refused.keys()))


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
