"""Refuse adapter shortcuts using unmodified Rust assertions."""
import re
import subprocess


def exercise(work, dest, env, records, test, variable, seeds):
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
                  and "assertion `left == right` failed" in output and expected in output)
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
