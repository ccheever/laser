"""Replay the source-specific Rust edits as equivalent K faults."""
import os
import re
from pathlib import Path
from publication import sources

# Each fault changes only the temporary K owner. During a stale retry
# command 11 saves the first reply. Command 13 releases it in place of
# re-reading the head. Phase 15 scans by repeatedly visiting an empty
# read with no pop before the normal dispatch.
FAULTS={
    "one_queue":[("s.closing or not waiting or s.run<8",
                  "ch_count(nodes:, lane: CH_APPLY)==0 and (s.closing or not waiting or s.run<8)")],
    "stale":[("if retry: return 12","if retry: return 11"),
             ("return ch_issue(nodes:, edit s:, lane: CH_RETRY, phase: 5, command: 6)",
              "let skipped=ch_front(nodes:, lane: CH_RETRY)\n\t\t\ts.ticket=skipped.ticket\n\t\t\treturn 13")],
    "light":[("CH_LIGHT: u64=4096","CH_LIGHT: u64=4097")],
    "queued_barrier":[("if ch_count(nodes:, lane: CH_BARRIER)!=0:",
                       "if ch_count(nodes:, lane: CH_APPLY)==0 and ch_count(nodes:, lane: CH_BARRIER)!=0:")],
    "first_busy":[("if phase==8 and value==1:","if false:")],
    "unbounded_reads":[("s.run==8","s.run==255"),("s.run<8","s.run<255")],
    "over_cap":[("if size>CH_CAP:","if size>CH_CAP+1:")],
    "scan":[("if phase==6: return ch_select(nodes:, edit s:, debt: value)",'''if phase==6 and ch_count(nodes:, lane: CH_READ)!=0:
		s.paid=ch_count(nodes:, lane: CH_APPLY)
		s.debt=value
	if phase==6 or phase==15:
		if s.paid!=0:
			s.paid-=1
			return ch_issue(nodes:, edit s:, lane: CH_READ, phase: 15, command: 4)
		let prior=s.debt
		return ch_select(nodes:, edit s:, debt: prior)'''),
            ("s.phase<1 or s.phase>5","s.phase<1 or (s.phase>5 and s.phase!=15)")],
    "reclaim_first":[("if s.closing or not waiting or s.run<8:",'''if ch_count(nodes:, lane: CH_READ)!=0:
		s.phase=14
		return 10
	if s.closing or not waiting or s.run<8:''')],
}


def named(d,run,root,libs,rustc,laser):
    d=d/"named"
    d.mkdir()
    tests=root/"store/collection-host/tests"
    os.environ.update(SEEDS=str(tests/"seeds.rs"),ORIGINAL_QUEUE=str(tests.parent/"src/queue.rs"))
    run(*rustc,"oracle/seeds.rs","-o",d/"seeds")
    cases=[row.split("\t") for row in run(d/"seeds").splitlines()]
    assert [row[0] for row in cases]==list(FAULTS)
    stock=libs["exact_collection_host"]
    source=sources(["types","price","native_store","queue","owner"])
    result={}
    for name,test,reason in cases:
        target=d/name
        target.mkdir()
        code=source
        for old,new in FAULTS[name]:
            assert code.count(old)==1,old
            code=code.replace(old,new)
        src=target/"queue.lsrk"
        src.write_text(code)
        run(laser,"build",src,"--release","--lean","--owner","ChQueue","--emit-abi",target/"q","--static-lib",target/"libq.a")
        os.environ["K_QUEUE"]=str(target/"q/queue.rs")
        # LIGHT is a public Rust constant used by the original mock store
        # as well as by the scheduler. Bind both sides to this K literal.
        light=re.search(r"const CH_LIGHT: u64=(\d+)",code)[1]
        adapter=Path("oracle/adapter/queue.rs").read_text()
        (target/"queue.rs").write_text(adapter.replace(", LIGHT};","};\npub const LIGHT: usize="+light+";"))
        lib=target/"lib.rs"
        lib.write_text(Path("oracle/adapter/lib.rs").read_text())
        rlib=target/"libadapted.rlib"
        run(*rustc,"--crate-name","adapted","--crate-type","rlib","--extern","exact_collection_host="+str(stock),
            "-L",target,"-lstatic=q",lib,"-o",rlib)
        run(*rustc,"--test",tests/"queue.rs","--extern","exact_collection_host="+str(rlib),
            "-L","dependency="+str(stock.parent),"-o",target/"test")
        output=run(target/"test","--exact",test,reject=True)
        assert reason in output and "1 failed" in output,(name,output[-800:])
        print("named K fault refused",name,flush=True)
        result[name]=dict(test=test,diagnostic=reason)
    return result


def descriptor(d,run,root,rustc,laser):
    from publication import admission_code
    seeds=(root/"store/collection-host/tests/seeds.rs").read_text()
    fixture=seeds.split('name: "unknown_collection",')[1]
    test=re.search(r'test: "([^"]+)"',fixture)[1]
    reason=re.search(r'words: "([^"]+)"',fixture)[1]
    before,after=re.findall(r'collections: &\[(\d+)\]',fixture)
    code=admission_code()
    assert before=="1" and code.count("spec[n-1]=binding")==1
    for name,value in [("valid","binding"),("invalid",after)]:
        target=d/name
        target.mkdir()
        src=target/"admission.lsrk"
        src.write_text(code.replace("spec[n-1]=binding","spec[n-1]="+value))
        run(laser,"build",src,"--release","--lean","--emit-abi",target/"gate","--static-lib",target/"libgate.a")
        os.environ["K_ADMISSION"]=str(target/"gate/admission.rs")
        run(*rustc,"oracle/binding.rs","-L",target,"-lstatic=gate","-o",target/"binding")
        diagnostic=run(target/"binding",reject=name=="invalid")
        if name=="invalid":
            assert diagnostic.strip()=="collection descriptor: "+reason,diagnostic
    print("named K fault refused unknown_collection",flush=True)
    return dict(test=test,diagnostic=reason)


if __name__=="__main__":
    import json
    from runenv import d,run,root,libs,rustc,laser,commands
    result=named(d,run,root,libs,rustc,laser)
    result["unknown_collection"]=descriptor(d,run,root,rustc,laser)
    path=Path(os.environ["CH_EVIDENCE"])
    evidence=json.loads(path.read_text())
    evidence["native_seed_replay"]=dict(rejected=len(result),cases=result,commands=commands)
    path.write_text(json.dumps(evidence,indent=2)+"\n")
