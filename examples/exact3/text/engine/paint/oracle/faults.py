"""Force a skipped dispatch and replace a successful cost in the exact same test."""
import os
import re
from assemble import scratch

def check(run, commands, staged, flags):
    target = scratch/"end_faults"
    target.mkdir(exist_ok=True)
    binding = (scratch/"native/engine.rs").read_text()
    start = binding.index("pub fn te_end_tick(")
    body = binding.index("\n",start)
    end = binding.index("    Ok(out_ret)",body)
    assert binding.index("LaserError::from_status(st)?;",body)<end
    # Keep every native edit intact in the second fault. Only hide the cost.
    binding = binding[:body] + """
    if std::env::var("TE_END_FAULT").as_deref()==Ok("skip") {
        eprintln!("TE_END_SKIP");
        return Err(LaserError::Fail(417));
    }
""" + binding[body:end] + """
    if out_ret>0 && std::env::var("TE_END_FAULT").as_deref()==Ok("free") {
        static SEEN: std::sync::Once = std::sync::Once::new();
        SEEN.call_once(|| eprintln!("TE_END_FREE"));
        return Ok(0);
    }
""" + binding[end:]
    (target/"engine.rs").write_text(binding)
    run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
        "-L","native=.","-l","static=engine","end_faults/engine.rs","-o","end_faults/libengine_k.rlib")
    overrides={key: v.replace(str(scratch/"libengine_k.rlib"),str(target/"libengine_k.rlib")) + f" -L dependency={target}"
               for key,v in flags.items()}
    name = "lines::paint::ends::tests::no_call_between_two_yields_reads_more_of_a_lines_end_than_the_paint_bound"
    result = {}
    for mode in ("control","skip","free"):
        attempt = run("cargo","test","--offline","--locked","--lib","-p","exact-text",
                      "--target-dir",target/"build",name,"--","--exact",cwd=staged,
                      env=dict(os.environ,TE_END_FAULT=mode,**overrides),probe=True)
        commands[-1]=commands[-1].replace("&& ",f"&& TE_END_FAULT={mode} ")
        if mode=="control":
            ok = attempt.returncode==0 and "test result: ok. 1 passed" in attempt.stdout
        else:
            ok = (attempt.returncode!=0 and "TE_END_"+mode.upper() in attempt.stdout and
                  "test result: FAILED. 0 passed; 1 failed" in attempt.stdout)
        if not ok:
            raise RuntimeError(mode+": "+attempt.stdout[-1600:])
        result[mode]=re.search("test result: [^\n]+", attempt.stdout)[0].split(" finished")[0]
    return dict(test=name,results=result)
