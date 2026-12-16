"""Require the portable tests and startup traces to detect early returns."""
from startup import startup
import re


def bypass(window, tree, d, run, samples):
    lib = window/"src/lib.rs"
    main = window/"src/main.rs"
    before = lib.read_text(),main.read_text()
    try:
        # Keep each process's exit status intact so the startup oracle
        # can compare messages independently for the three paths.
        body = before[0].replace("let (kind, a, b) =", "return Ok(true); let (kind, a, b) =")
        lib.write_text(body.replace("let mut dst =", "return String::new(); let mut dst ="))
        body = before[1].replace("let path = format!", "return String::new(); let path = format!")
        main.write_text(body.replace("let command = win_start(cfg!(windows)",
            'if cfg!(windows) && args.len()==0 {return Err(String::new());} let command = win_start(cfg!(windows)'))
        log = run("cargo","test","--offline","--locked","-p","exact-windows",
                  "--test","window",cwd=tree,reject=True)
        failed = sorted(re.findall(r"^test (\w+) \.\.\. FAILED$",log,re.M))
        assert failed, log[-900:]
        wrong = startup(window,tree,d,run)
        assert len(samples)==len(wrong)
        changes = [i for i,(a,b) in enumerate(zip(samples,wrong)) if a!=b]
        assert changes==[0,1,2,3,4], changes
        return dict(dispatch=failed,startup=changes)
    finally:
        lib.write_text(before[0])
        main.write_text(before[1])


def trace_calls(window, tree, d, run, samples, baseline, stock=False):
    """Measure successful returns from K in the same tests as stock Rust."""
    path = window/"src/bindings.rs"
    if not stock:
        saved = path.read_text()
        pattern = r"(let st = unsafe \{ laser_(win_\w+)\(.*?\n    LaserError::from_status\(st\)\?;)"
        def marker(m):
            return m[1]+f'\n    eprintln!("K_RETURN {{}} {m[2]}", std::thread::current().name().unwrap());'
        path.write_text(re.sub(pattern, marker, saved))
    traces = []
    try:
        log = run("cargo","test","--offline","--locked","-p","exact-windows",
                  "--test","window","--","--show-output",cwd=tree)
        assert sorted(re.findall(r"^test (\w+) \.\.\. ok$",log,re.M))==baseline
        assert startup(window,tree,d,run,traces)==samples
    finally:
        if not stock:
            path.write_text(saved)
    hits = re.findall(r"K_RETURN (\w+) win_(\w+)",log)
    cases = {test:sorted({name for t,name in hits if t==test}) for test in baseline}
    if stock:
        assert not hits and not any(traces)
        return {"dispatch":sorted(cases),"startup":len(traces)}
    for test,seen in cases.items():
        assert "dispatch" in seen, (test,seen)
        if test.startswith("editable_"):
            assert "message" in seen, (test,seen)
        else:
            assert "coordinate" in seen, (test,seen)
    for (windows,args,_,_),trace in zip(samples,traces):
        if not windows or len(args)!=1:
            assert trace==["start","message"], trace
        elif args[0]=="missing.plan":
            assert trace==["start","start","problem"], trace
        elif args[0]=="malformed.plan":
            assert trace==["start"]*3+["problem"], trace
        else:
            assert trace==["start"]*4, trace
    return dict(dispatch=cases,startup=traces)


def answer_controls(window, tree, d, run, samples, original):
    """Run each challenged entry and also discard a real call in favor of stock."""
    import json
    import os
    from pathlib import Path
    bindings = window/"src/bindings.rs"
    saved = bindings.read_text()
    test = window/"tests/answers.rs"
    source = (window/"tests/window.rs").read_text()
    probe = source[:source.index("#[test]")]+"mod stock {\n"+original[original.index("pub use"):]+"\n}\n"
    probe += """
#[test]
fn dispatch_reply() {
    let stock = stock::dispatch(&mut boot(),stock::Input::Close,Ok).unwrap();
    let answer = dispatch(&mut boot(),Close,Ok).unwrap();
    assert!(!stock);
    let observed = if std::env::var_os("DISCARD").is_some() {stock} else {answer};
    assert!(observed,"ignored changed Close reply");
}
"""
    edits = {"dispatch":"if prev==0 && event==9 {out_ret=10;}",
             "start":"if prev==0 && windows && argc==0 {out_ret=5;}",
             "message":"dst[0]=b'!';", "problem":"dst[0]=b'!';"}
    def edit(m):
        code=edits.get(m[2])
        if not code:
            return m[1]
        return m[1]+f'\n    if std::env::var("WINDOW_REPLY").as_deref()==Ok("{m[2]}") {{ {code} }}'
    try:
        bindings.write_text(re.sub(r"(let st = unsafe \{ laser_win_(\w+)\(.*?\n    LaserError::from_status\(st\)\?;)",edit,saved))
        test.write_text(probe)
        os.environ.pop("WINDOW_REPLY",None)
        os.environ.pop("DISCARD",None)
        assert startup(window,tree,d,run)==samples
        os.environ["WINDOW_REPLY"]="dispatch"
        cmd=("cargo","test","--offline","--locked","-p","exact-windows","--test","answers")
        assert "test dispatch_reply ... ok" in run(*cmd,cwd=tree)
        os.environ["DISCARD"]="1"
        assert "ignored changed Close reply" in run(*cmd,cwd=tree,expected=101)
        os.environ.pop("DISCARD")
        exe=Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples/port_startup"
        refused=["dispatch"]
        for name,i in [("start",1),("message",1),("problem",3)]:
            os.environ["WINDOW_REPLY"]=name
            stock=samples[i][3]
            altered=samples[0][3] if name=="start" else "!"+stock[1:]
            log=run(exe,*samples[i][1],cwd=d,expected=1)
            assert log.startswith("Error: "),log
            answer=json.loads(log[7:])
            assert answer==altered and stock!=altered,(answer,altered)
            refused.append(name)
        return refused
    finally:
        os.environ.pop("WINDOW_REPLY",None)
        os.environ.pop("DISCARD",None)
        test.unlink(missing_ok=True)
        bindings.write_text(saved)
