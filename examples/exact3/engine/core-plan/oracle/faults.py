"""Refuse adapter shortcuts using unmodified Rust assertions."""
import re
import subprocess


def exercise(work, dest, env, records, test, variable, seeds, location="state/settings_tests.rs"):
    cmd = ["cargo", "test", "--offline", "--locked", "-p", "exact-core-plan",
           "--lib", test, "--", "--exact", "--test-threads=1"]
    for seed, expected in [("control", None), *seeds.items()]:
        result = subprocess.run(cmd, cwd=dest, env=dict(env, **{variable: seed}),
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        output = result.stdout
        (work / f"{variable}-{seed}.log").write_text(output)
        passed = re.findall(r"^test (.*?) \.\.\. ok$", output, re.M)
        failed = re.findall(r"^test (.*?) \.\.\. FAILED$", output, re.M)
        if expected is None:
            ok = result.returncode == 0 and passed == [test] and not failed
        else:
            ok = (result.returncode != 0 and failed == [test] and not passed
                  and f"panicked at engine/core-plan/src/{location}:" in output
                  and expected in output)
        entry = dict(command=" ".join(cmd), fault_variable=variable, variant=seed,
                     status=result.returncode, exit=int(not ok))
        if expected:
            entry["mutation_refused"] = ok
        records.append(entry)
        print(entry, flush=True)
        if not ok:
            raise RuntimeError(f"{variable} {seed} gave an unexpected outcome\n{output[-700:]}")


def settings_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes",
             "CP_SETTINGS_FAULT", dict(bind="left: Some(Number(12.0))", load="left: Some(Number(12.0))",
                                       reply="left: Some(Number(12.0))", save="left: []"))
    exercise(work, dest, env, records,
             "state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes",
             "CP_BOOT_FAULT", dict(admit='Err` value: "skipped admission"', launch='Err` value: "skipped launch"',
                                   reply="left: Some(Number(12.0))"))


def check_boot(log, expected, item):
    """Match live option loans with the unmodified boot.rs mount arguments."""
    results = {}
    for line in expected.splitlines():
        if line.startswith("admission\t126\t"):
            _, _, _, _, args, status, output = line.split("\t")
            entry, offered, width, now, column, linked = map(int, args.split(","))
            if not linked and width == 390 * 64 and status == "0":
                flags, pixels, conversions = map(int, output.split(","))
                results[entry, offered] = (flags, pixels)
    calls = re.findall(r"^K boot (\d+) (\d+) (\d+) (\d+)$", log, re.M)
    received = [tuple(map(int, row)) for row in calls]
    inputs = [(0, 0), (1, 1), (2, 7), (3, 15)] + [(0, 0)] * 3
    if received != [(entry, offered, *results[entry, offered]) for entry, offered in inputs]:
        raise RuntimeError(f"boot options differ from stock {received}")
    item["boot_options"] = received

def image_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::work_tests::a_guard_switch_moves_the_read_set_and_its_subscription",
             "CP_IMAGE_FAULT", dict(skip="left: [0]", reply="left: [0, 1]", candidate="left: [0, 1]"),
             location="state_work_tests.rs")
