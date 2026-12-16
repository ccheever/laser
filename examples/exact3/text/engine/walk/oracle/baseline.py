"""Use the same profile, same dependencies and no return instrumentation."""
from pathlib import Path
from statistics import median
import re
import json
import os
import platform
import shutil
import owner

from assemble import here, link_contracts
from groups import fragment, members
from integrate import flags_for
from run import commands, compiler_pin, laser, run, rust_pin, scratch
from workspace import prepare
from stage import stage_walk, support

folder = Path(__file__).parent
source = "\n".join(fragment(here / path) for path in support)+"\n"
source += "\n".join(fragment(path) for path in members("walk"))+"\n"
(scratch/"engine.lsrk").write_text(link_contracts(source))
run(laser,"build","engine.lsrk","--lean","--release","--target=native64","--emit-abi","native")
run("clang","-std=c11","-ffp-contract=off","-O3","-c","native/engine.c","-o","engine.o")
run("ar","rcs","libengine.a","engine.o")
run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
    "-L","native=.","-l","static=engine","native/engine.rs","-o","libengine_k.rlib")
# The compact driver uses stack records. Meter the owner separately.
assert not any(name in (scratch/"native/engine.c").read_text()
               for name in ("malloc(", "realloc(", "calloc("))
version = run(laser, "--version").strip()
pin = re.search(r"git=([0-9a-f]{40})", version)[1]
assert pin == compiler_pin()
result = dict(compiler_version=version, workload="measure and solve four widths 100 times", order=["Rust","K","Rust repeat"],
              compiler_pin=pin,rust_pin=rust_pin,rustc=run("rustc","--version").strip(),
              host=platform.platform(), ns=[], peak_live_bytes=[])
for side in ("stock","walk"):
    root = prepare(side)
    if side=="walk":
        stage_walk(root/"text/engine/src")
        run("clang","-std=c11","-ffp-contract=off","-O3","-DTE_OWNER=1","-include",
            here/"oracle/meter.h","-c","te_walk/te_walk.c","-o","walk_meter.o")
        run("ar","rcs","libwalk_meter.a","walk_meter.o")
    examples=root/"text/engine/examples"
    examples.mkdir(exist_ok=True)
    text=(folder/"bench.rs").read_text()
    (examples/"walk_time.rs").write_text(text)
    meter = 'let high=memory::peak(&mut batch);'
    if side=="walk":
        # The small timed paragraph fits inline. Force the column arena
        # past its inline limit before resetting the peak for measurement.
        meter = """{
            let mut sh = DeterministicShaper { em: 10. };
            let long=Prepared::new(&Items::plain(&"abc ".repeat(100)), &[TextStyle::default()],
                                   Settings::default(), &mut sh).unwrap();
            black_box(long.measure_block(LineOffer::width(LayoutUnit::from_raw(400)),None));
            memory::require_owners(1);
        }
        """ + meter
    meter += ' println!("{} {}", high, check); return;'
    (examples/"walk_memory.rs").write_text("mod memory;\n"+text.replace("// MEMORY", meter))
    (examples/"memory").mkdir(exist_ok=True)
    shutil.copyfile(here/"oracle/memory.rs",examples/"memory/mod.rs")
    for name in ("walk_time","walk_memory"):
        flags = flags_for(True) if side=="walk" else {}
        if side=="walk" and name=="walk_memory":
            # The example and its exact-text dependency resolve the same
            # transitive crate name. The timing executable is already linked.
            owner.link(run,archive="walk_meter")
            flags["RUSTFLAGS"]+=" --cfg walk_meter"
        log=run("cargo","build","--release","--locked","--offline","-p","exact-text",
                "--example",name,"--message-format=json",cwd=root,env=dict(os.environ,**flags))
        matches = [json.loads(line) for line in log.splitlines() if line.startswith("{")]
        executable, = [m["executable"] for m in matches if m.get("executable") and m["target"]["name"]==name]
        shutil.copy(executable,scratch/(side+"_"+name))
for key, binary, pairs in (("ns","time",11), ("peak_live_bytes","memory",3)):
    for i in range(pairs):
        row=[0,0,0]
        for arm in ([0,1,2] if i%2==0 else [1,0,2]):
            side=("stock","walk","stock")[arm]
            sample,answer=map(int,run("./"+side+"_walk_"+binary).split())
            assert result.setdefault("checksum",answer)==answer
            row[arm]=sample
        print(key, *row, flush=True)
        result[key].append(row)
    result["median_"+key]=list(map(median,zip(*result[key])))
result["commands"]=commands
(folder.parent/"bench.json").write_text(json.dumps(result,indent=2)+"\n")
print("median ns",result["median_ns"],"peak heap",result["median_peak_live_bytes"])
