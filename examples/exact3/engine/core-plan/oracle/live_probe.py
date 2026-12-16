"""Run the clocks lane's live probes against stock and the joined session ABI."""
import json
from pathlib import Path
import re
import shutil


def compare(run, build, rust, dest, env, manifests):
    files = [Path(f) for line in manifests.splitlines() if line.startswith("{")
             for f in json.loads(line).get("filenames", []) if f.endswith((".rlib", ".so", ".dylib"))]
    flags = sorted({f"-Ldependency={path.parent}" for path in files})
    for name in ("exact_core", "exact_core_data", "exact_schema", "exact_num"):
        library, = [p for p in files if re.fullmatch("lib" + name + "(-[a-f0-9]+)?.rlib", p.name)]
        flags.extend(["--extern", f"{name}={library}"])

    sample = Path("clocks/oracle/probe_live.rs").read_text()
    marker = '    wide.time_zone = "x".repeat(131072);'
    assert sample.count(marker) == 1
    sample = sample.replace(marker, '''    for end in ["é", "ê", "ê", "ê/0/0", "ê", ""] {
        wide.locale = "x".repeat(65535) + end;
        wide.time_zone = "UTC".into();
        let (s, changed) = core.turn(|turn| sample.stage(turn, &mut names, 0., &wide)).unwrap();
        println!("PROBE split {changed} {:?} {:?}", s.due(), s.has_text(id));
        sample = s;
    }
    wide.locale = ctx.locale.clone();
''' + marker)
    outputs = []
    for mode, base in [("stock", rust), ("overlay", dest)]:
        path = build / ("live_" + mode)
        path.mkdir()
        source = base / "engine/core-plan/src/live_time.rs"
        (path / "live_time.rs").write_text(source.read_text() + "\n" + sample)
        main = "extern crate alloc;\nmod vocab { pub use exact_schema::PropId; }\nmod live_time;\n"
        extra = []
        if mode == "overlay":
            shutil.copyfile(source.with_name("live_bridge.rs"), path / "live_bridge.rs")
            main += '''mod native {include!(concat!(env!("SESSION_ABI"), "/session.rs"));}
mod state {pub use crate::native::ffi as clock_abi;}
'''
            extra = ["-Lnative=" + env["LIVE_ABI"], "-lstatic=live",
                     "-Lnative=" + env["SESSION_ABI"], "-lstatic=session"]
        (path / "main.rs").write_text(main)
        exe = "./live_" + mode + "/probe"
        run(2, "rustc", "--crate-name", "live_probe", "--edition=2021", "-Awarnings",
            "--test", *flags, *extra, path / "main.rs", "-o", exe)
        output = run(2, exe, "--test-threads=1", "--nocapture")
        (path / "output.log").write_text(output)
        outputs.append(re.findall(r"PROBE [^\n]+", output))
    if len(outputs[0]) < 29 or outputs[0] != outputs[1]:
        raise RuntimeError("live context pages diverged from stock")
    return len(outputs[0])
