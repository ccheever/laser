"""Build real stock-body substitutions after the unmodified suites have finished.

One test binary contains an independent selector for each adapter method.
Run it twice on the same passing case, once per selector position. Require
the missing call to reject the Rust answer even when the test still passes.
"""
from collections import defaultdict
from pathlib import Path
import os, re, shutil

import gates


def span(source, method):
    # These files are rustfmt-formatted, with the closing brace at the
    # same indentation as the signature, including multi-line signatures.
    sig = re.search(r"(?m)^( *)(?:pub(?:\(\w+\))? )?fn "+method+r"\b",source)
    start = source.index("{",sig.start())+1
    end = source.index("\n"+sig[1]+"}",start)
    return sig.start(),start,end


def substitutions(ws):
    methods=defaultdict(set)
    for row in gates.MANIFEST.read_text().splitlines():
        file,method,binding=row.split("\t")
        rel=Path("session/src")/("" if file=="record.rs" else "state")/file
        stock=(Path(os.environ["RUST_TREE"])/rel).read_text()
        if re.search(r"\bfn "+method+r"\b",stock):
            methods[rel,method].add(binding)
    for rel,method in methods:
        original=(Path(os.environ["RUST_TREE"])/rel).read_text()
        path=ws/rel
        adapter=path.read_text()
        _,start,end=span(original,method)
        body=original[start:end]
        if method=="record":
            a,_,b=span(original,"edited")
            p=adapter.index("    pub(super) fn record(")
            adapter=(adapter[:p]+original[a:b]+"\n    }\n"+adapter[p:]
                     +"\nuse std::collections::{HashMap, HashSet};\n"
                     +original[original.index("const ANSWERS:"):original.index("impl<E:")]
                     +original[original.index("fn is_edit("):])
        if method=="request":
            body="request(all,ticket,|t| self.declared_target(t)).ok()"
        if method=="recorded":
            body="let (turn,cursor)=(t,c);"+body
        if method=="input":
            body="let detail=d;"+body
        _,p,_=span(adapter,method)
        selector='if std::env::var("HISTORY_ORIGINAL").as_deref()==Ok("'+method+'")'
        adapter=adapter[:p]+"\n"+selector+" { return {"+body+"\n}; }\n"+adapter[p:]
        path.write_text(adapter)
    return methods


def exercise(work,ws,run,section,src):
    originals={ws/"session/src"/f:(ws/"session/src"/f).read_text()
               for f in ("record.rs","state/between.rs","state/replies.rs","state/layout.rs")}
    try:
        methods=substitutions(ws)
        src.write_text(src.read_text()+"\n"+Path("oracle/short.rs").read_text()+"\n"+Path("oracle/adapter/probe.rs").read_text())
        build=run("cargo","test","--offline","--locked","-p","exact-session","--lib","--no-run",
                  cwd=ws,log="original-build.log")
    finally:
        for file,data in originals.items():
            file.write_text(data)
    exe=Path(re.search(r"Executable unittests src/lib.rs \(([^)]+)\)",build.stdout)[1])
    if not exe.is_absolute(): exe=ws/exe
    rejected={}
    for (file,method),bindings in methods.items():
        # Each chosen witness already failed the missing-ABI-call control.
        candidates={section["bypass_rejected"][key] for key in bindings}
        for case in sorted(candidates):
            results=[]
            for variant in ("linked",method):
                folder=work/"substitution"/method/variant
                if folder.exists(): shutil.rmtree(folder)
                folder.mkdir(parents=True)
                os.environ.update(HISTORY_HITS=str(folder),HISTORY_ORIGINAL=variant)
                try:
                    result=run(exe,"--exact",case,cwd=ws/"session",log=method+"-"+variant+".log")
                    assert "1 passed" in result.stdout,case
                finally:
                    os.environ.pop("HISTORY_HITS")
                    os.environ.pop("HISTORY_ORIGINAL")
                results.append({f.name for f in folder.iterdir()})
            missing=(results[0]-results[1]) & bindings
            if missing:
                rejected[method]=dict(case=case,missing=sorted(missing))
                break
        assert method in rejected,(file,method,candidates,bindings)
    section["substitution_entries"]=len(methods)
    section["substitution_rejected"]=rejected
    print(len(rejected),"Rust answers rejected on passing cases",flush=True)
