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
