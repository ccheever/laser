"""Refuse an early return at each local binding in a second scratch build."""
import json
import os
from pathlib import Path
import re
import answers
import hashlib

INDEXED = ("indexed_indirect","parity_compute_written_indexed_indirect_buffer")
STEADY = ("indexed_indirect","steady_indexed_indirect_frames_make_zero_allocations")
LOSS = ("spike","simulated_device_loss_and_recovery_reproduces_bytes")
HASH = ("lib","gm_control_hash")
SPECIAL = {
    **{name: ("registration","archive_does_not_publish_a_pipeline_from_an_aborted_batch")
       for name in ("gm_resources_key_part","gm_signal_open","gm_signal_finish")},
    "gm_resources_reason": ("lib","gm_control_reason"),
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
        let value=actual::{name}({args})?;
        static RETURNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !RETURNED.swap(true, std::sync::atomic::Ordering::Relaxed) {{
            eprintln!("GM_RETURN {name}");
        }}
        Ok(value)
    }}''')
    return "\n".join(code)

def verify(tree, work, cargo, run):
    src = tree/"metal/src"
    originals = {p:p.read_text() for p in (src/"resources.rs",src/"indirect.rs")}
    # Lock the reviewed call sites as well as the names. A discarded
    # K result followed by a Rust calculation still enters the binding.
    checked=json.loads(Path("resources/oracle/adapter-digests.json").read_text())
    assert {p.name:hashlib.sha256(data.encode()).hexdigest() for p,data in originals.items()}==checked, "review changed Metal adapter result consumers"
    entered = set()
    try:
        for p, text in originals.items():
            includes = re.findall(r'mod (\w+) \{\s*include!\(concat!\(env!\("GM_WORK"\), "/abi/(gm_\w+).rs"',text)
            assert includes, p
            for alias,file in includes:
                names = sorted(set(re.findall(rf"\b{alias}::(gm_\w+)\(",text)))
                if not names:
                    continue
                entered.update(names)
                include = f'include!(concat!(env!("GM_WORK"), "/abi/{file}.rs"));'
                assert text.count(include)==1, file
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
        with (src/"resources.rs").open("a") as out:
            msg,=re.findall(r'format!\(("(?:missing Metal variant ).*?")\)',ref)
            out.write("""
#[test]
fn gm_control_reason() {
    let key = (ShaderKey([255; 32]), [9u8; 32]);
    assert_eq!(diagnostic(10, &key.0.0, &key.1), format!("""+msg+"""));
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
        args=("--lib","--test","spike","--test","indexed_indirect","--test","parity",
              "--test","registration","--no-run","--message-format=json")
        binaries=answers.binaries(run(cargo(tree,*args),"controls-build.log"))
        stock=answers.stock(work,cargo,run,args)
        compared={}
        result={}
        for name in sorted(entered):
            target,case=targets.get(name,INDEXED)
            key=(target,case)
            if key not in result:
                # Compare the two passing executions for every direct binding.
                # One original test can exercise many entries in a single run.
                baseline=run([binaries[target],case,"--nocapture"],"baseline-"+target+"-"+case+".log")
                original=run([stock[target],case,"--nocapture"],"answer-"+target+"-"+case+".log")
                compared[key]=(baseline,original)
                result[key]=[]
            baseline,original=compared[key]
            answers.receipt(baseline,case,name)
            try:
                answers.receipt(original,case,name)
            except answers.MissingReturn:
                pass
            else:
                raise AssertionError("accepted stock result without K for "+name)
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
