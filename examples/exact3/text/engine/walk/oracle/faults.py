"""After the untouched suites, exercise single-line calls and capture dependency replies."""
import hashlib
import os
from pathlib import Path

folder = Path(__file__).parent
scratch = Path(os.environ["TMPDIR"])


def check(run, commands, staged, flags):
    path = staged / "text/engine/src/lines/walk.rs"
    source = path.read_text()
    limits = {}
    for workspace, options in [(scratch/"stock", {}), (staged, flags)]:
        target = workspace / "text/engine/src/lines/walk.rs"
        original = target.read_text()
        try:
            target.write_text(original + (folder/"limits.rs").read_text())
            log = run("cargo","test","--offline","--locked","-p","exact-text","--lib","te_walk_limit_probe",
                      cwd=workspace,env=dict(os.environ,**options))
            assert "1 passed" in log
            limits[workspace.name] = "passed"
        finally:
            target.write_text(original)
    anchor = "            let status ="
    assert source.count(anchor) == 1
    # The tape records raw provider replies. The owner now applies the
    # reference's min/max before giving the fit interval to the scan.
    probe = source.replace(anchor, """
            #[cfg(test)] {
                let mut raw=r;
                if j.phase == 22 {
                    raw.a=index(p.trim_start_at(start));
                    raw.b=index(p.trim_end_at(end));
                    assert_eq!(r.a, raw.a.min(j.cell));
                    assert_eq!(r.b, raw.b.max(r.a));
                }
                record_reply(j, &raw, line);
            }
""" + anchor)
    probe += (folder / "transcript.rs").read_text()
    probe += """
#[test]
fn te_driver_trace() {
    let mut data=Vec::new();
    let mut emit=|row:&[u32]| {
        data.extend(u32::try_from(row.len()).unwrap().to_le_bytes());
        for x in row { data.extend(x.to_le_bytes()); }
    };
""" + (folder / "driver.rs").read_text() + """
    assert!(data.as_slice() == include_bytes!(concat!(env!("TMPDIR"),"/driver.bin")));
    std::fs::write(std::path::Path::new(env!("TMPDIR")).join("observed.bin"),&data).unwrap();
    data.clear();
    let mut emit=|row:&[u32]| {
        data.extend(u32::try_from(row.len()).unwrap().to_le_bytes());
        for x in row { data.extend(x.to_le_bytes()); }
    };
""" + (folder / "advance.rs").read_text() + """
    assert!(data.as_slice() == include_bytes!(concat!(env!("TMPDIR"),"/advance.bin")));
}
"""
    # Exercise the solver in the negative controls as well as both single-line APIs.
    try:
        path.write_text(probe)
        log = run("cargo","test","--offline","--locked","-p","exact-text","--lib","te_driver_trace",
                  cwd=staged,env=dict(os.environ,**flags))
        assert "1 passed" in log
        source_extra = probe.replace('    std::fs::write', """
    let mut sh = DeterministicShaper { em: 10. };
    let p = Prepared::new(&Items::plain("abc def"), &[TextStyle::default()], Settings::default(), &mut sh).unwrap();
    assert!(p.tight_width_exact(LayoutUnit::from_raw(3000), LayoutUnit::from_raw(1), None).is_ok());
    std::fs::write""")
        path.write_text(source_extra)
        refused = controls(run, commands, staged, flags)
    finally:
        path.write_text(source)
    got = (scratch/"observed.bin").read_bytes()
    assert got == (scratch/"driver.bin").read_bytes(), "line results or provider transcript changed"
    import runpy
    corpus = runpy.run_path(str(folder/"corpus.py"))["capture"](run,commands,flags)
    return dict(limits=limits, driver_sha256=hashlib.sha256(got).hexdigest(), refused=refused, corpus=corpus)


def controls(run, commands, root, flags):
    """Suppress each generated entry before dispatch in a test-only binding."""
    import json
    import re
    names = set((folder/"native.txt").read_text().split())
    names.update(["te_prepared_core_next_line_exact", "te_prepared_core_next_line_fast"])
    used = set(re.findall(r"(?:engine_k|k)::(te_\w+)\(", "".join(
        p.read_text() for p in (folder/"adapter").glob("*.rs"))))
    assert used == names, (used-names, names-used)
    binding = (scratch/"native/engine.rs").read_text()
    corrupt = {
        "te_walk_advance": "out_ret.at = 0; out_ret.more = 0;",
        "te_walk_settings": "out_ret.direction = 2;",
        "te_walk_outcome_is_exact": "out_ret = !out_ret;",
        "te_walk_outcome_into_inner": "out_ret = 1;",
        "te_walk_step": "out_ret.tag = 3;",
        "te_prepared_core_tight_width_exact": "out_ret = 2;",
    }
    for name in sorted(names):
        control = """
    if std::env::var("TE_MISSING").as_deref()==Ok("NAME") {
        eprintln!("BYPASSED NAME");
        return Err(LaserError::Fail(417));
    }
""".replace("NAME", name)
        binding, count = re.subn(r"(?m)^pub fn "+name+r"\(.*\{\n", lambda m:m[0]+control, binding)
        assert count==1
        # A stock fallback after a successful K call would hide the changed
        # answer. Require the ordinary comparison to notice every such fault.
        fault = """
    if std::env::var("TE_CORRUPT").as_deref()==Ok("NAME") {
        eprintln!("CORRUPTED NAME");
        CHANGE
    }
""".replace("NAME", name).replace("CHANGE", corrupt.get(name, "out_ret.phase = 0;"))
        pattern = r"(?ms)^pub fn "+name+r"\(.*?LaserError::from_status\(st\)\?;"
        binding, count = re.subn(pattern, lambda m:m[0]+fault, binding)
        assert count == 1
    (scratch/"negative.rs").write_text(binding)
    run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
        "-L","native=.","-l","static=engine","negative.rs","-o","libnegative.rlib")
    # Exercise the separate storage owner through its actual generated ABI.
    owner = (scratch/"te_walk/te_walk.rs").read_text()
    methods = set(re.findall(r"pub fn r#(\w+)\(", owner))
    assert methods == set(re.findall(r"store\.(\w+)\(", (folder/"adapter/walk.rs").read_text())) - {"create"}
    for method in sorted(methods):
        name = "owner_"+method
        names.add(name)
        failure = {"safe":"1-value", "refit":"-1"}.get(method, "false")
        before = """
        if std::env::var("TE_MISSING").as_deref()==Ok("NAME") {
            eprintln!("BYPASSED NAME");
            return Err(Error::Refused);
        }
""".replace("NAME",name)
        after = """
        if std::env::var("TE_CORRUPT").as_deref()==Ok("NAME") {
            eprintln!("CORRUPTED NAME");
            return Ok(WRONG);
        }
""".replace("NAME",name).replace("WRONG",failure)
        pattern = r"(?ms)(^    pub fn r#"+method+r"\([^\n]+\{\n)(.*?^        status\(.*?\)\?;)"
        owner, n = re.subn(pattern, lambda m:m[1]+before+m[2]+after, owner)
        assert n==1
    (scratch/"bad_owner.rs").write_text(owner)
    import runpy
    runpy.run_path(str(folder/"owner.py"))["link"](run,"bad_owner.rs",output="libbad_owner.rlib")
    env=dict(os.environ,**{k:v.replace("libengine_k.rlib","libnegative.rlib") +
        " --extern te_walk="+str(scratch/"libbad_owner.rlib") for k,v in flags.items()})
    log=run("cargo","test","--offline","--locked","--no-run","--message-format=json",
            "-p","exact-text","--lib",cwd=root,env=env)
    entries = [json.loads(l) for l in log.splitlines() if l.startswith("{")]
    exe, = [Path(m["executable"]) for m in entries if m.get("executable") and m["profile"]["test"]]
    args=[exe,"te_driver_trace","--nocapture"]
    assert "1 passed" in run(*args,cwd=root,env=env)
    refused = {}
    for key, marker in [("TE_MISSING","BYPASSED "), ("TE_CORRUPT","CORRUPTED ")]:
        refused[key] = []
        for name in sorted(names):
            attempt=run(*args,cwd=root,env=dict(env,**{key:name}),probe=True)
            commands[-1]=commands[-1].replace("&& ", "&& "+key+"="+name+" ")
            assert attempt.returncode and marker+name in attempt.stdout and "FAILED" in attempt.stdout, (name,attempt.stdout[-600:])
            refused[key].append(name)
    return refused
