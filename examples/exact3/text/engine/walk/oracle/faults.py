"""After the untouched suites, exercise single-line calls and capture dependency replies."""
import hashlib
import os
from pathlib import Path

folder = Path(__file__).parent
scratch = Path(os.environ["TMPDIR"])


def check(run, commands, staged, flags):
    path = staged / "text/engine/src/lines/walk.rs"
    source = path.read_text()
    anchor = "            let status ="
    assert source.count(anchor) == 1
    probe = source.replace(anchor, "            #[cfg(test)] record_reply(j, &r, line);\n"+anchor)
    probe += (folder / "transcript.rs").read_text()
    probe += """
#[test]
fn te_driver_trace() {
    let mut data=Vec::new();
    let mut emit=|row:&[u32]| {
        data.extend((row.len() as u32).to_le_bytes());
        for x in row { data.extend(x.to_le_bytes()); }
    };
""" + (folder / "driver.rs").read_text() + """
    std::fs::write(std::path::Path::new(env!("TMPDIR")).join("observed.bin"),data).unwrap();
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
    return dict(driver_sha256=hashlib.sha256(got).hexdigest(), refused=refused, corpus=corpus)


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
    for name in sorted(names):
        control = """
    if std::env::var("TE_MISSING").as_deref()==Ok("NAME") {
        eprintln!("BYPASSED NAME");
        return Err(LaserError::Fail(417));
    }
""".replace("NAME", name)
        binding, count = re.subn(r"(?m)^pub fn "+name+r"\(.*\{\n", lambda m:m[0]+control, binding)
        assert count==1
    (scratch/"negative.rs").write_text(binding)
    run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
        "-L","native=.","-l","static=engine","negative.rs","-o","libnegative.rlib")
    env=dict(os.environ,**{k:v.replace("libengine_k.rlib","libnegative.rlib") for k,v in flags.items()})
    log=run("cargo","test","--offline","--locked","--no-run","--message-format=json",
            "-p","exact-text","--lib",cwd=root,env=env)
    entries = [json.loads(l) for l in log.splitlines() if l.startswith("{")]
    exe, = [Path(m["executable"]) for m in entries if m.get("executable") and m["profile"]["test"]]
    args=[exe,"te_driver_trace","--nocapture"]
    assert "1 passed" in run(*args,cwd=root,env=env)
    for name in sorted(names):
        attempt=run(*args,cwd=root,env=dict(env,TE_MISSING=name),probe=True)
        commands[-1]=commands[-1].replace("&& ", "&& TE_MISSING="+name+" ")
        assert attempt.returncode and "BYPASSED "+name in attempt.stdout and "FAILED" in attempt.stdout, (name,attempt.stdout[-600:])
    return sorted(names)
