"""Refuse an early return at each local binding in a second scratch build."""
import json
import os
from pathlib import Path
import re
import subprocess

INDEXED = ("indexed_indirect","parity_compute_written_indexed_indirect_buffer")
STEADY = ("indexed_indirect","steady_indexed_indirect_frames_make_zero_allocations")
LOSS = ("spike","simulated_device_loss_and_recovery_reproduces_bytes")
HASH = ("lib","gm_control_hash")
SPECIAL = {
    **{name: ("registration","archive_does_not_publish_a_pipeline_from_an_aborted_batch")
       for name in ("gm_resources_collect","gm_resources_key","gm_signal_open","gm_signal_finish")},
    "gm_flight_failure": ("lib","gm_control_failure"),
    "gm_resources_bytes": HASH, "gm_resources_word": HASH,
    "gm_resources_sampler": ("parity","parity_texture_arrays_mips_and_samplers"),
    "gm_resources_depth": ("parity","switching_to_disabled_depth_clears_the_encoder_state"),
    "gm_flight_clear": LOSS,"gm_flight_recycle": STEADY,
}

def wrappers(abi, names):
    code = []
    for name in names:
        match = re.search(rf"pub fn {name}\((.*?)\) -> Result<.*?> \{{",abi)
        assert match, name
        args = ", ".join(arg.split(":")[0].strip() for arg in match[1].split(","))
        # A second panic during unwind can abort before the harness reports
        # the failed case. Never inject another fault during cleanup.
        code.append(match[0]+f'''
        if !std::thread::panicking() && std::env::var("GM_REFUSE").as_deref() == Ok("{name}") {{
            return Err(LaserError::Fail(369811));
        }}
        actual::{name}({args})
    }}''')
    return "\n".join(code)

def verify(tree, work, cargo, run):
    src = tree/"metal/src"
    originals = {p:p.read_text() for p in (src/"resources.rs",src/"indirect.rs")}
    entered = set()
    try:
        for p, text in originals.items():
            for module in ("resources","resource_plan","resource_tables","resource_flight","resource_effects","keys","callbacks","objects","owners","directory"):
                file = "gm_"+module
                alias = "directory" if module=="directory" else file
                names = sorted(set(re.findall(rf"\b{alias}::(gm_\w+)\(",text)))
                if not names:
                    continue
                entered.update(names)
                include = f'include!(concat!(env!("GM_WORK"), "/abi/{file}.rs"));'
                assert text.count(include)==1, module
                abi = (work/"abi"/(file+".rs")).read_text()
                body = "mod actual {"+include+"}\npub use actual::*;\n"+wrappers(abi,names)
                text=text.replace(include,body)
            p.write_text(text)
        # HashMap has been replaced by the K directory. Exercise the public
        # Hasher methods separately and compare with the pinned private body.
        ref=(Path(os.environ["RUST_TREE"])/"gpu/metal/src/resources.rs").read_text()
        stock=ref[ref.index("#[derive(Default)]"):ref.index("pub(super) type Map")]
        with (src/"resources.rs").open("a") as out:
            out.write("\n#[cfg(test)] mod hash_reference {use super::*;\n"+stock+"""
}
#[test]
fn gm_control_hash() {
    let mut a=FxHasher::default();
    let mut b=hash_reference::FxHasher::default();
    a.write(b"Gpu"); b.write(b"Gpu");
    assert_eq!(a.finish(),b.finish());
    a.write_u32(7); b.write_u32(7);
    assert_eq!(a.finish(),b.finish());
}
""")
        # The two hardware error branches cannot both be forced from a
        # validated frame. Compare the strings with the pinned source.
        ref=(Path(os.environ["RUST_TREE"])/"gpu/metal/src/indirect.rs").read_text()
        size,encoder=re.findall(r'\.ok_or\(("[^"]+")\)',ref)
        with (src/"indirect.rs").open("a") as out:
            out.write(f"""
#[test]
fn gm_control_failure() {{
    assert_eq!(clamp_failure(true),{size});
    assert_eq!(clamp_failure(false),{encoder});
}}
""")
        # Shared directory controls also cover empty, erase and loss.
        targets = dict(SPECIAL)
        targets["gm_directory_clear"]=LOSS
        output = run(cargo(tree,"--lib","--test","spike","--test","indexed_indirect",
                           "--test","parity","--test","registration","--no-run","--message-format=json"),"controls-build.log")
        binaries = {}
        for line in output.splitlines():
            if not line.startswith("{"):
                continue
            row=json.loads(line)
            if row.get("reason")=="compiler-artifact" and row.get("executable"):
                target=row["target"]["name"]
                binaries["lib" if target=="exact_gpu_metal" else target]=row["executable"]
        result={}
        for name in sorted(entered):
            target,case=targets.get(name,INDEXED)
            key=(target,case)
            if key not in result:
                baseline=run([binaries[target],case],"baseline-"+target+"-"+case+".log")
                assert case+" ... ok" in baseline,case
                result[key]=[]
            try:
                os.environ["GM_REFUSE"]=name
                output=run([binaries[target],case],"skip-"+name+".log",expected_failure=True)
                assert "Fail(369811)" in output and case+" ... FAILED" in output, name
            finally:
                os.environ.pop("GM_REFUSE",None)
            result[key].append(name)
            print("Refused",name,flush=True)
        assert entered and sum(map(len,result.values()))==len(entered)
        return {target+"/"+case:rows for (target,case),rows in result.items()}
    finally:
        for p,text in originals.items():
            p.write_text(text)
