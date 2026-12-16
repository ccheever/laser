"""Witness a successful ABI return once per function and Rust test thread."""
import re
from . import perturb
import json
import subprocess
import os
from pathlib import Path

def trace(bindings, work):
    src = Path(bindings).read_text()
    def insert(m):
        call=('''
    if std::env::var_os("TERM_SKIP").as_deref()==Some(std::ffi::OsStr::new("FUNCTION")) {
        // Mark the first bypass in this test process, including hot per-cell calls.
        static MARK: std::sync::Once = std::sync::Once::new();
        MARK.call_once(|| {
            std::fs::write(std::env::var_os("TERM_SKIPPED").unwrap(), "FUNCTION").unwrap();
        });
        return Ok(Default::default());
    }
    ''' +m[0]+'''
    thread_local! { static SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    SEEN.with(|seen| {
        if !seen.replace(true) {
            use std::io::Write;
            let mut f=std::fs::OpenOptions::new().create(true).append(true)
                .open(std::env::var_os("TERM_WITNESS").unwrap()).unwrap();
            let line=format!("{}\\tFUNCTION\\n",std::thread::current().name().unwrap_or(""));
            f.write_all(line.as_bytes()).unwrap();
        }
    });
''').replace("FUNCTION",m[1])
        return perturb.inject(src,m,call)
    instrumented,n = re.subn(r"let st = unsafe \{ laser_(term_\w+)\(.*\n    LaserError::from_status\(st\)\?;",insert,src)
    assert n and n==src.count("pub fn term_")
    output = work/"instrumented.rs"
    output.write_text(instrumented+perturb.support)
    return str(output)

def calls(log, witness):
    tests={k:set() for k in re.findall(r"^test (\S+) \.\.\. ok$",log,re.M)}
    for line in witness.read_text().splitlines():
        test,fn=line.split("\t")
        if test in tests:
            tests[test].add(fn)
    return {test:sorted(fns) for test,fns in sorted(tests.items())}

# This set is independent of the observed trace. An adapter which never
# enters K cannot remove its obligations by producing an empty trace.
def require_witnesses(exercised, package):
    controls={
        "image::tests::seeded_a_reader_that_reads_the_whole_file_is_refused",
        "image::tests::seeded_an_unbounded_header_check_is_refused",
        "non_terminal_links_refuse_terminal_surface_and_surface_sample",
    }
    assert not {name for name,fns in exercised.items() if not fns}-controls
    if package=="exact-terminal":
        required=set(Path("oracle/adapter/required.txt").read_text().split())
        if os.name!="posix":
            required.discard("term_unix_ready")
        missing=required-set().union(*exercised.values())
        assert not missing, f"K calls missing: {sorted(missing)}"

def negative_controls(exercised, package, tree, work, run):
    # Cargo chooses test paths and features. Never guess its artifact layout.
    messages=run("cargo","test","--offline","--locked","-p",package,
                 "--no-run","--message-format=json",cwd=tree)
    by_test={}
    for line in messages.splitlines():
        m=json.loads(line)
        if m["reason"]!="compiler-artifact" or not m["profile"]["test"] or not m["executable"]:
            continue
        exe=Path(m["executable"])
        directory=Path(m["manifest_path"]).parent
        listing=subprocess.check_output([exe,"--list"],cwd=directory,text=True)
        for name in re.findall(r"^(\S+): test$",listing,re.M):
            if name in exercised:
                by_test[name]=(exe,directory)
    witness=work/"control.calls"
    skipped=work/"skipped"
    results={}
    for fn in sorted(set().union(*exercised.values())):
        candidates=sorted((name for name,fns in exercised.items() if fn in fns),
                          key=lambda name:(len(exercised[name]),len(name)))
        # A run may fail the Rust assertion or lose the required return.
        # Require that the fault actually ran in that test before accepting either.
        for name in candidates:
            exe,directory=by_test[name]
            witness.write_text("")
            skipped.unlink(missing_ok=True)
            p=subprocess.run([exe,"--exact",name],cwd=directory,capture_output=True,text=True,
                env=dict(os.environ,TERM_WITNESS=str(witness),TERM_SKIP=fn,TERM_SKIPPED=str(skipped)),timeout=240)
            assert skipped.exists() and skipped.read_text()==fn, (name,fn,p.stdout,p.stderr)
            actual=calls(p.stdout,witness).get(name,[])
            assert fn not in actual
            results[fn]=dict(test=name,exit=p.returncode,refused_by="rust" if p.returncode else "trace")
            if p.returncode: break
            # Sample a second caller when the first only observes the trace.
            if name!=candidates[0]: break
        ordered=[results[fn]["test"]]+[t for t in candidates if t!=results[fn]["test"]]
        results[fn]["perturbed"]=perturb.require_effect(fn,ordered,by_test,work)
    return results


def answer_controls(integration, work, run):
    """Cover every export with at least one assertion-sensitive skip."""
    binary=work/"answers"
    run("rustc","--edition=2021","--test","-O","-L",work,"-lstatic=terminal",
        "oracle/answers.rs","-o",binary)
    witness=work/"answers.calls"
    witness.write_text("")
    os.environ["TERM_WITNESS"]=str(witness)
    observed=calls(run(binary),witness)["answers"]
    exports=set(re.findall(r"pub fn (term_\w+)\(",Path(os.environ["TERM_BINDINGS"]).read_text()))
    covered=set()
    for result in integration.values():
        controls=result["negative_controls"]
        covered.update(controls)
        weak={fn for fn,control in controls.items() if control["refused_by"]=="trace"}
        assert weak<=set(observed), sorted(weak-set(observed))
    assert exports==covered.union(observed), sorted(exports-covered-set(observed))
    skipped=work/"skipped"
    for fn in observed:
        skipped.unlink(missing_ok=True)
        witness.write_text("")
        run(binary,answer_fault=fn)
        assert skipped.read_text()==fn and fn not in witness.read_text().split()
    return dict(exports=len(exports),assertions_refused=observed)
