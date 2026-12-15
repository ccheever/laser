"""Negative controls run only in a scratch build of the generated ABI."""
import json
import os
import re
import shutil
import subprocess

# One isolated test or argument predicate per use. A different caller of
# the same binding must not be able to satisfy the negative control.
CASES = {}
def case(name, test, condition="true", target="state"):
    CASES[name] = (target, test, condition)


for name in ("path_header", "path_size", "path", "absolute.directory"):
    case(name, "harvest", target="harvest")
for name in ("message", "capacity", "retry", "plan"):
    case(name, "harvest_reasons", target="reasons")
for field in (1, 2):
    case(f"needs.{field}", "harvest_reasons", f"field == {field}", "reasons")
for name in ("segmented", "chunk", "width"):
    case(name+".directory", "wide_path")
    case(name+".message", "wide_message")
case("suffix", "wide_path")
case("piece", "wide_message")
case("absolute.admission", "start_sites")
case("install.partition", "selected_directory", "partition")
case("install.source", "selected_directory", "source")
case("decode.product", "product")
case("decode.envelope", "a_flat_origin_links_only_its_envelope_reader", target="flat_link")
case("reason.account", "accounts::an_account_directory_refuses_an_installation_origin_before_any_file",
     "account", "start")
case("reason.engine", "start_sites", "!account")
case("writer.drop", "harvest_state", "event == 0")
case("writer.join", "start_sites", "event == 1")
case("writer.transfer", "boundaries", "event == 2")
case("writer.detach", "boundaries", "event == 3")
case("deadline.start", "start_sites")
case("deadline.end", "single_answer", 'std::panic::Location::caller().file().ends_with("drive.rs")')
case("time", "promises::a_pump_with_nothing_queued_returns_waiting_and_changes_nothing", target="start")
case("hand", "harvest_state")
case("notify", "boundaries")
for stage in (0, 1):
    case(f"reader.{stage}", "start_sites", f"stage == {stage}")
for stage in (0, 20, 25, 21, 24):
    case(f"admit.{stage}", "start_sites", f"stage == {stage}")
case("admit.23", "paged::a_paged_start_runs_the_paged_writer_over_a_complete_load", "stage == 23", "start")
case("launch.initial", "start_sites", "stage == 0")
case("launch.resume", "start_sites", "stage == 20")
case("run.command", "single_answer", "step == 3")
case("run.completion", "single_answer", "step == 21")


def exercise(tree, scratch, run):
    bindings = (scratch/"ost.rs").read_text()
    entries = re.findall(r"^pub fn ost_(\w+)\(", bindings, re.M)
    assert sorted(entries) == sorted({key.split(".")[0] for key in CASES}), entries
    directory = scratch/"skipped"
    directory.mkdir(exist_ok=True)
    shutil.copyfile(scratch/"libost.a", directory/"libost.a")

    def inject(match):
        # Return once so an unwinding Writer can still run its real destructor.
        arms = "\n".join(f'        Ok("{key}") => {condition},'
                         for key, (_, _, condition) in CASES.items()
                         if key.split(".")[0] == match[1])
        return '#[track_caller]\n' + match[0] + '''
    static SKIPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let skip = match std::env::var("OST_SKIP").as_deref() {
%s
        _ => false,
    };
    if skip && !SKIPPED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return Err(LaserError::Fail(987654));
    }
''' % arms

    (directory/"ost.rs").write_text(re.sub(r"^pub fn ost_(\w+)\(.*\{", inject, bindings, flags=re.M))
    command = ["cargo", "test", "--offline", "--locked", "-p", "exact-origin-start",
               "--no-run", "--message-format=json"]
    for target in sorted({target for target, _, _ in CASES.values()}):
        command.extend(["--test", target])
    os.environ["OST_LIB"] = str(directory)
    try:
        log = run(3, command, tree)
        binaries = {}
        for line in log.splitlines():
            if line.startswith("{"):
                item = json.loads(line)
                if item.get("executable"):
                    binaries[item["target"]["name"]] = item["executable"]
        rejected = {}
        for name, (target, test, _) in CASES.items():
            result = subprocess.run([binaries[target], "--exact", test], cwd=tree,
                                    env=dict(os.environ, OST_SKIP=name), timeout=60,
                                    text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            (directory/(name+".log")).write_text(result.stdout)
            assert (result.returncode and "Fail(987654)" in result.stdout
                    and f"test {test} ... FAILED" in result.stdout), (name, result.stdout[-800:])
            rejected["ost_"+name] = target+" --exact "+test
        print(f"{len(rejected)} skipped ABI call sites rejected", flush=True)
        return rejected
    finally:
        os.environ["OST_LIB"] = str(scratch)
