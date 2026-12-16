"""Inject one omission or one wrong result in an otherwise real release link."""
from workspace import run


def faults(group):
    if group not in ("layout", "frame"):
        return []
    methods = [
        ("fx_targets_append", "skip", "return Ok(());"),
        ("fx_targets_at", "replace", "out_ret.size = 0;"),
        ("fx_targets_finish", "skip", "return Ok(true);"),
        ("fx_run", "replace", "out_ret = 2;"),
        ("fx_pending_push", "skip", "return Ok(0);"),
        ("fx_pending_pop", "replace", "out_ret = false;"),
    ]
    if group=="frame":
        methods.extend([
            ("fx_children_open", "skip", "return Ok(false);"),
            ("fx_children_open", "replace", "walk[0]=0; walk[4]=0;"),
        ])
    return methods


def inject(body, group):
    for name, mode, code in faults(group):
        start = body.index("pub fn "+name+"(")
        stop = body.index("\n}", start)
        at = (body.index("\n", start) if mode=="skip"
              else body.index("\n    Ok(", start, stop))
        token = mode+"-"+name
        body = body[:at] + '''
    {
    static FAULT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *FAULT.get_or_init(|| std::env::var("FX_TEST_FAULT").as_deref() == Ok("''' + token + '''")) {
        eprintln!("injected ''' + token + '''");
        ''' + code + '''
    }
    }''' + body[at:]
    return body


def reject(cmd, work, env, label):
    group = work.name[3:-3]
    refused = {}
    for name, mode, _ in faults(group):
        token = mode+"-"+name
        log = label+"-"+token+".log"
        p = run(*cmd, cwd=work, env={**env, "FX_TEST_FAULT":token}, log=log, success=False)
        assert p.returncode and "injected "+token in p.stdout and "test result: FAILED." in p.stdout, log
        refused[token] = True
        print(label, "refused", token, flush=True)
    return refused
