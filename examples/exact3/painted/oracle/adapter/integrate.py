import os,re,shutil
from pathlib import Path


def fault(src, entry, answer):
    """Enable an early return only in the copied adapter under test."""
    start = src.index("{", src.index("fn "+entry+"(")) + 1
    hook = 'if std::env::var("LANE_SKIP_K").as_deref()==Ok("'+entry+'"){return '+answer+';}'
    return src[:start]+hook+src[start:]


def negative(cargo, report, name, *args, expected=None):
    env = dict(os.environ, LANE_SKIP_K=name)
    p = cargo(*args, env=env, check=False)
    failure = p.stdout+p.stderr
    if p.returncode:
        assert "panicked at" in failure and "could not compile" not in failure, failure[-1000:]
        reason = "assertion or unwrap failed"
    else:
        assert expected is not None and p.stdout != expected, "skipped K survived: "+name
        reason = "differs from stock trace"
    report.setdefault("skipped_k", {})[name] = reason

def body(source, name):
    start = re.search(r"(?m)^( *)pub fn "+name+r"(?:<[^>]*>)?\(", source)
    pos = source.index("{", start.end()) + 1
    return source[pos:source.index("\n"+start[1]+"}", pos)]


def controls(code, original, entries):
    """Second build only. Select one original body at a time."""
    for name, (site, changed) in entries.items():
        assert code.count(site) == 1, (name, site)
        condition = 'std::env::var("LANE_CORRUPT").as_deref()==Ok("'+name+'")'
        code = code.replace(site, changed.replace("FAULT", condition).replace("RESULT", site))
        start = code.index("{", code.index("fn "+name+("<" if name.startswith("run_") else "("))) + 1
        hook = 'if std::env::var("LANE_STOCK").as_deref()==Ok("'+name+'"){'
        hook += 'std::fs::write(std::env::var_os("LANE_MARK").unwrap(), b"stock").unwrap();'
        hook += 'return (|| {'+body(original, name)+'})();}\n'
        code = code[:start]+hook+code[start:]
    return code


def sensitivity(cargo, report, dest, name, args, expected=None):
    """A corrupt K answer must change the outcome. A Rust bypass must fail this gate."""
    marker = dest / ("stock-" + name)
    marker.unlink(missing_ok=True)
    env = dict(os.environ, LANE_CORRUPT=name, LANE_MARK=str(marker))
    for bypass in (False, True):
        if bypass:
            env["LANE_STOCK"] = name
        p = cargo(*args, env=env, check=False)
        if p.returncode:
            assert "panicked at" in p.stdout+p.stderr and "could not compile" not in p.stderr, p.stderr[-1800:]
        affected = bool(p.returncode) or (expected is not None and p.stdout != expected)
        assert affected != bypass and marker.exists() == bypass, (name, bypass, p.stderr[-1200:])
    report.setdefault("stock_bypasses_refused", []).append(name)


def suite(cargo, dest, label):
    run = cargo("test","-p","exact-painted","--no-fail-fast","--","--test-threads=1",check=False)
    (dest/(label+".log")).write_text(run.stdout+run.stderr)
    counts = re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',run.stdout)
    failures = sorted(re.findall(r'^test (\S+) \.\.\. FAILED$',run.stdout,re.M))
    totals = [sum(map(int,c)) for c in zip(*counts)]
    assert counts and totals[0] and totals[1]==len(failures), run.stderr[-2000:]
    assert bool(run.returncode)==bool(failures) and "could not compile" not in run.stderr, run.stderr[-2000:]
    return totals, failures, run.stdout


def integrate(cargo,workspace,tree,crate,dest,report):
    target=workspace/crate
    orig=tree/crate
    os.environ["PAINT_ORACLE"]=str(Path("oracle").resolve())
    os.environ["LANE_ABI"]=str(dest/"painted.rs")
    src=(orig/"src/lib.rs").read_text()
    stock, failures, output = suite(cargo, dest, "stock")
    report["stock_failures"] = failures
    report["stock_counts"] = stock
    try:
        prefix=src[:src.index("fn accessible(")].replace("#![forbid(unsafe_code)]","")
        code=prefix+Path("oracle/adapter/read.rs").read_text()
        for name,answer in [("read",'Err("skipped".into())'),("read_accessibility",'Err("skipped".into())'),
                            ("require_clips","Ok(())"),("display_text","String::new()"),("accessibility_text","String::new()")]:
            code=fault(code,name,answer)
        (target/"src/lib.rs").write_text(code)
        (target/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native='+str(dest)+'");println!("cargo:rustc-link-lib=static=painted");println!("cargo:rerun-if-changed='+str(dest/'libpainted.a')+'");}')
        counts, observed, overlay = suite(cargo, dest, "integration")
        report["overlay_failures"] = observed
        report.update(zip(["passed","failed","ignored"],counts))
        report["dependent"]="None at this pin"
        assert (stock,failures)==(counts,observed), (stock,failures,counts,observed)
        if observed:
            report["failure"]=overlay[overlay.index("---- "):]
            assert ("hidden@1x holds" in output)==("hidden@1x holds" in overlay)
        print("Integrated",counts,observed,flush=True)
        for name in ["read","read_accessibility"]:
            negative(cargo, report, name, "test", "-p", "exact-painted", "--test", "changes")
        args=("run","-q","-p","exact-painted","--example","lane_painted")
        trace=cargo(*args).stdout
        frozen=Path("oracle/vectors.txt").read_text()
        assert trace and frozen.endswith(trace), "overlay text differs from Rust"
        for name in ["require_clips","accessibility_text","display_text"]:
            negative(cargo, report, name, *args, expected=trace)
        # A second, test-only build adds the original helper routines.
        code += src[src.index("fn accessible("):src.index("/// Accessibility remains")]
        code += src[src.index("fn control_owner("):src.index("/// Read the applied")]
        changes = {
            "read": ("k::painted_read(revision, full, &rows, &pool, &colour, &mut buf).unwrap()",
                     "{let v=RESULT; if full && FAULT {-2}else{v}}"),
            "read_accessibility": ("if result == -1 {", "let result=if !full && FAULT {-2}else{result}; RESULT"),
            "require_clips": ("k::painted_require(&tags, &mut message).unwrap()", "{let v=RESULT; if FAULT {0}else{v}}"),
            "display_text": ("k::painted_text(tree, &src, &mut dst).unwrap()",
                             "{let v=RESULT; if !tree && FAULT {0}else{v}}"),
            "accessibility_text": ("dst.truncate(n as usize);", "RESULT if tree && FAULT {dst.clear();}"),
        }
        assert set(changes)==set(report["skipped_k"])
        (target/"src/lib.rs").write_text(controls(code,src,changes))
        for name in changes:
            if name in ("read","read_accessibility"):
                sensitivity(cargo,report,dest,name,("test","-p","exact-painted","--test","changes"))
            else:
                sensitivity(cargo,report,dest,name,args,trace)
    finally:
        shutil.copyfile(orig/"src/lib.rs",target/"src/lib.rs")
        (target/"build.rs").unlink(missing_ok=True)
