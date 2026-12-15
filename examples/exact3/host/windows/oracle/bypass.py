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
        changes = [i for i,(a,b) in enumerate(zip(samples,wrong,strict=True)) if a!=b]
        assert changes==[0,1,2,3,4], changes
        return dict(dispatch=failed,startup=changes)
    finally:
        lib.write_text(before[0])
        main.write_text(before[1])
