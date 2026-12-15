"""Prove that the Rust entry points reach the generated K bindings."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess


def bindings(work, run):
    # Instrument only a disposable binding. For an omission, return before
    # calling the ABI. A separate marker distinguishes zero-valued results
    # (e.g. a new request) from absence of the call that produced them.
    def hook(match):
        name = match[1]
        early = "true" if name == "fh_draw_valid" else "Default::default()"
        return match[0] + f"""
static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
if *SKIP.get_or_init(|| {{
    let omit = std::env::var("FH_OMIT").as_deref() == Ok("{name}");
    let dir = std::path::PathBuf::from(std::env::var_os("FH_MARKERS").unwrap());
    let file = if omit {{ "omitted" }} else {{ "{name}" }};
    std::fs::write(dir.join(file), "{name}").unwrap();
    omit
}}) {{ return Ok({early}); }}
"""
    code = (work/"host.rs").read_text()
    marked = re.sub(r"^pub fn (fh_\w+)\(.*\) -> Result<.*> \{", hook, code, flags=re.M)
    (work/"observed.rs").write_text(marked)
    run("rung3", "rustc", "--edition=2021", "-O", "--crate-name", "fh_k",
        "--crate-type=rlib", "observed.rs", "-Lnative=.", "-lstatic=fh",
        "-o", work/"libobserved.rlib")
    return ["--extern", "fh_k="+str(work/"libobserved.rlib"), "-Ldependency="+str(work)]


def check(work, root, run, info):
    directory = work/"bypass"
    if directory.exists():
        shutil.rmtree(directory)
    shutil.copytree(root, directory)
    package = directory/"store/file-host/src"
    for file, observer in [("fault.rs","fault"), ("debt.rs","options"),
                           ("native/names.rs","names"), ("native/names.rs","draw")]:
        with (package/file).open("a") as stream:
            stream.write("\n"+Path("core/oracle",observer+".rs").read_text())
    extern = bindings(work, run)
    old = os.environ["RUSTFLAGS"]
    try:
        os.environ["RUSTFLAGS"] = " ".join(extern)
        text = run("rung3","cargo","test","--offline","--locked","--release",
                   "--target-dir",work/"bypass-target","-p","exact-store-file-host",
                   "--lib","--no-run","--message-format=json",cwd=directory)
    finally:
        os.environ["RUSTFLAGS"] = old
    output = [json.loads(line) for line in text.splitlines() if line.startswith("{")]
    binary, = [entry["executable"] for entry in output if entry.get("executable")]
    constants = work/"observed_constants"
    run("rung3","rustc","--edition=2021","-O",*extern,
        Path("oracle/adapter/constants.rs").resolve(),"-o",constants)
    truth = run("rung3",work/"constants")
    markers = work/"markers"
    rows = Path("core/oracle/vectors.txt").read_text().splitlines()
    expected = {"names": [s for s in rows if s.split()[0] in {"stage","class","tally","draw","latch"}],
                "fault": [s for s in rows if s.split()[0] in {"match","fault"}]}
    def trial(case, omit=""):
        if markers.exists():
            shutil.rmtree(markers)
        markers.mkdir()
        env = dict(os.environ, FH_MARKERS=str(markers), FH_OMIT=omit)
        env["FH_BOUNDARY"] = str(Path("oracle/vectors.txt").resolve())
        for key in ["names","fault","publish"]:
            env["FH_"+key.upper()+"_TRACE"] = str(markers/(key+".txt"))
        command = [constants] if case=="constants" else [binary,"--exact",case]
        outcome = subprocess.run(command,cwd=directory,capture_output=True,text=True,
                                 env=env,timeout=60)
        ok = outcome.returncode==0
        if case=="constants":
            ok &= outcome.stdout==truth
        else:
            ok &= "test "+case+" ... ok" in outcome.stdout
        for key in expected:
            if case.endswith("fh_core_"+key+"_vectors"):
                f = markers/(key+".txt")
                ok &= f.exists() and f.read_text().splitlines()==expected[key]
        if omit:
            assert (markers/"omitted").read_text()==omit, (case,omit)
        else:
            assert ok,(case,outcome.stderr[-800:],outcome.stdout[-800:])
        return ok, {f.name for f in markers.glob("fh_*")}

    cases = [
        "constants",
        "fault::fh_core_fault_vectors",
        "debt::fh_checked_options",
        "native::names::fh_core_names_vectors",
        "native::names::fh_live_draw",
        "native::create_tests::creation_costs_what_its_steps_write",
        "service_tests::a_strict_commit_on_an_empty_segment_writes_one_frame_pair",
        "service_tests::a_commit_replies_before_its_worker_charge",
        "held_tests::a_light_request_is_32_entries_and_65_536_request_bytes",
        "held_tests::replay_refusal_does_not_seal_the_preceding_strict_group",
        "native::names::fh_live_put",
    ]
    # Require the original entry points even when a changed adapter
    # no longer mentions one of them. Also cover newly introduced calls.
    required = set("""
        fh_admit fh_begin fh_constant fh_control_step
        fh_draw_valid fh_draw_word fh_fault_matches fh_fault_model
        fh_fault_refusal fh_fault_step fh_fault_visible fh_light
        fh_made fh_measure fh_metadata_step fh_name_account
        fh_name_class fh_names_state fh_names_step fh_native_options
        fh_parent_len fh_record fh_service fh_service_default
        fh_stage_path fh_stream_step fh_tally fh_write_step
    """.split())
    for base in ("oracle/adapter","core/oracle/adapter"):
        for f in Path(base).glob("*.rs"):
            required.update(re.findall(r"fh_k::(fh_\w+)\(",f.read_text()))
    preferred = {
        "fh_light": "held_tests::a_light_request_is_32_entries_and_65_536_request_bytes",
        "fh_admit": "held_tests::replay_refusal_does_not_seal_the_preceding_strict_group",
        "fh_native_options": "debt::fh_checked_options",
        "fh_write_step": "native::names::fh_live_put",
    }
    witness = {}
    for case in cases:
        _, calls = trial(case)
        for name in sorted(calls):
            if name not in witness or preferred.get(name)==case:
                witness[name] = case
        print("observed",case,len(calls),flush=True)
    assert set(witness)==required,required-witness.keys()
    refused = {}
    for name,case in sorted(witness.items()):
        ok, calls = trial(case,name)
        assert not (ok and name in calls), (name, case, "accepted a bypass")
        refused[name] = "missing call" if ok else "changed outcome"
        print("bypass",name,refused[name],flush=True)
    info["bypass"] = dict(cases=cases, witnesses=witness, rejected=refused)
