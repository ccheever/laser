"""Audit individual production files with kmutate and the committed K replay."""
import hashlib, loans, shutil
from test_reports import complete
import csv, json, os, re, signal, subprocess, sys, tempfile
from pathlib import Path
here=Path.cwd()
out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
if os.environ.get("KMUTATE_ROOT"):
    out=Path(os.environ["TXN_AUDIT_OUT"])
else:
    os.environ["TXN_AUDIT_OUT"]=str(out)

def focus(replay,before,after):
    # Build the reverse call graph before mutation. Keep EVERY test that
    # can reach the altered declaration, then close over its dependencies.
    # A mutated guard can remove a call, so selecting from the mutant
    # alone would be unsound. Unchanged copies run all users of the file.
    pattern=r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)"
    matches=list(re.finditer(pattern,replay))
    decl={m[1]:replay[m.start():(matches[i+1].start() if i+1<len(matches) else len(replay))]
          for i,m in enumerate(matches)}
    assert len(decl)==len(matches)
    changed=set(re.findall(pattern,before))
    if before!=after:
        difference=next(i for i,(x,y) in enumerate(zip(before,after)) if x!=y)
        changed={list(re.finditer(pattern,before[:difference]))[-1][1]}
    users={}
    refs={}
    for name,body in decl.items():
        refs[name]=set(re.findall(r"\w+",re.sub(r"//[^\n]*","",body))) & decl.keys()
        for word in refs[name]: users.setdefault(word,set()).add(name)
    def closure(seed,edges):
        todo=list(seed)
        seen=set(todo)
        while todo:
            for word in edges.get(todo.pop(),()):
                if word not in seen:
                    seen.add(word)
                    todo.append(word)
        return seen
    tests=[k for k in closure(changed,users) if k.startswith("test_la_txn_")]
    assert tests,changed
    keep=closure(tests,refs)
    mutant=replay.replace(before,after)
    starts=list(re.finditer(pattern,mutant))
    assert [m[1] for m in starts]==list(decl)
    def emit(names):
        return "\n".join(mutant[m.start():(starts[i+1].start() if i+1<len(starts) else len(mutant))]
                         for i,m in enumerate(starts) if m[1] in names)
    # Try the small direct fixtures first. A survivor still has to pass
    # the full reachable set, including generated turn and root vectors.
    if len(keep)>100:
        direct=[k for k in tests if refs[k]&changed]
        small=[k for k in direct if len(closure([k],refs))<100]
        if small:
            yield emit(closure(small,refs))
    yield emit(keep)

if os.environ.get("KMUTATE_ROOT"):
    with tempfile.TemporaryDirectory(dir=out) as d:
        test=Path(d)/"fault.lsrk"
        original=Path(os.environ["TXN_ORIGINAL"])
        path=Path(os.environ["TXN_FILE"])
        replay=(out/"audit.lsrk").read_text()
        before=loans.transaction_body((original/path).read_text())
        assert replay.count(before)==1,path
        try:
            stages=list(focus(replay,before,loans.transaction_body(path.read_text())))
        except Exception:
            (out/"selection-error.txt").write_text(str(path))
            raise
        fast=sys.argv[1:]==["--fast"]
        source=stages[0] if fast else stages[-1]
        test.write_text(loans.focused(replay,source,Path(d),out))
        # kmutate runs both commands in the same disposable copy.
        # A passing fast stage sometimes covered the entire closure.
        mark=here/".fast-pass"
        key=hashlib.sha256(test.read_bytes()).hexdigest()
        if not fast and mark.exists() and mark.read_text()==key:
            sys.exit(0)
        p=subprocess.Popen([os.environ["LASER"],"test",test,"--json"],
                           stdout=subprocess.PIPE,start_new_session=True)
        try:
            stdout,_=p.communicate(timeout=300)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid,signal.SIGKILL)
            p.wait()
            (out/"timeout.txt").write_text(str(path))
            sys.exit(124)
        try:
            result=json.loads(stdout)
            entry,=result["entries"]
            assert Path(entry["path"]).resolve()==test.resolve()
            if entry["status"]=="rejected":
                # Retry a rejected subset with every reachable test.
                assert p.returncode and result["entry_errors"]
                if fast and len(stages)>1: sys.exit(0)
            else:
                complete(result,test)
                assert bool(p.returncode)==bool(result["failed"])
                if fast and result["ok"]: mark.write_text(key)
        except Exception:
            (out/"invalidated.txt").write_bytes(stdout)
            raise
        sys.stdout.buffer.write(stdout)
        sys.exit(p.returncode)
