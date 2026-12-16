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


def run_faults(work, dest, env, records):
    missing = 'Err` value: "link the evaluator for a stateful plan"'
    exercise(work, dest, env, records,
             "state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes",
             "CP_RUN_FAULT", dict(skip=missing, reply=missing, action="left: Some(Number(13.0))"))


def check_runs(log, item):
    """Check each active evaluator request against the live response."""
    from collections import Counter
    stack = []
    sites = Counter()
    requests = Counter()
    for line in log.splitlines():
        if line.startswith("K run "):
            mode, call = map(int, line.split()[2:])
            sites[mode] += 1
            if mode < 5:
                if call != 0x100000003 and (mode != 0 or call != 0):
                    raise RuntimeError(f"unresolved evaluator {line}")
            else:
                if call != (1 << 32) + {5:3, 6:1, 7:4}[mode]:
                    raise RuntimeError(f"incorrect initial evaluator {line}")
                stack.append(call)
        elif line.startswith("K evaluated "):
            call, reply, after = map(int, line.split()[2:])
            if not stack or stack.pop() != call:
                raise RuntimeError(f"unexpected evaluator response {line}")
            target = call & 0xffffffff
            requests[target, reply] += 1
            if reply == 2:
                if target not in (1, 2) or after != call + 1:
                    raise RuntimeError(f"incorrect fallback {line}")
                stack.append(after)
            elif after != (1 << 32) + (6 if reply else 7 if target == 4 else 5):
                raise RuntimeError(f"incorrect evaluator result {line}")
    if stack or min(sites[2], sites[5], sites[6], sites[7], requests[1, 0],
                    requests[2, 0], requests[3, 0], requests[4, 0], requests[4, 1]) == 0:
        raise RuntimeError(f"incomplete evaluator history {sites} {requests} {stack[:3]}")
    item.update(run_sites=dict(sites), evaluator_replies={f"{k}/{v}":n for (k,v),n in requests.items()})


def timer_faults(work, dest, env, records):
    missing = "assertion failed: state.timers[1].armed"
    exercise(work, dest, env, records,
             "state::timers::tests::frame_timer_uses_frame_interval_across_init_gate_step_and_live_reschedule",
             "CP_TIMER_FAULT", dict(skip=missing, reply=missing),
             location="state/timers.rs")


def style_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "tests::chained_and_resource_guarded_computed_styles_admit_and_refuse_open_arms",
             "CP_STYLE_FAULT", dict(skip="skipped style binding", reply="InvalidPlan"),
             location="tests.rs")


def check_style_calls(log, item):
    """Observe both callback choices during mount and two actions."""
    from collections import Counter
    retained = {}
    counts = Counter()
    for line in log.splitlines():
        if line.startswith("K style prepare "):
            binding, request, token = map(int, line.split()[3:])
            kind = request & 255
            if (kind not in (1, 2) or request != binding << 32 | kind << 8 | kind
                    or token != (request & ~255) | 3 or binding in retained):
                raise RuntimeError(f"unexpected style registration {line}")
            retained[binding] = (kind, token)
        if line.startswith("K style publish "):
            binding, token, action = map(int, line.split()[3:])
            if retained.get(binding) != (action - 3, token):
                raise RuntimeError(f"unexpected style provider {line}")
            counts[binding] += 1
    if {kind for kind, token in retained.values()} != {1, 2} or any(counts[b]!=3 for b in retained):
        raise RuntimeError(f"incomplete style applications {retained} {counts}")
    item.update(style_applications=sum(counts.values()), style_bindings=len(retained))


def region_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::list::work_tests::a_replacement_in_the_kept_order_changes_its_rows_in_place",
             "CP_REGION_FAULT", dict(skip="InvalidPlan", reply="InvalidPlan"),
             location="state/list/work_tests.rs")


def live_faults(work, env, records):
    """The countdown is a differential probe in the public session harness."""
    for variant, answer in [("control", None), ("skip", "None"), ("reply", "Some((17.0, LiveTime))")]:
        result = subprocess.run(["./harvest", "--clock-check"], cwd=work / "adapted_session",
                                env=dict(env, CP_LIVE_FAULT=variant), text=True, capture_output=True)
        (work / f"CP_LIVE_FAULT-{variant}.log").write_text(result.stderr)
        if answer is None:
            ok = result.returncode == 0 and "clock_context\t0\t" in result.stdout
        else:
            ok = (result.returncode != 0 and "countdown deadline after epoch" in result.stderr
                  and "left: " + answer in result.stderr and "right: Some((1000.0, LiveTime))" in result.stderr)
        entry = dict(command="./harvest --clock-check", fault_variable="CP_LIVE_FAULT", variant=variant,
                     status=result.returncode, exit=int(not ok))
        if answer is not None:
            entry["mutation_refused"] = ok
        records.append(entry)
        print(entry, flush=True)
        if not ok:
            raise RuntimeError(f"deadline probe {variant} failed\n{result.stderr[-700:]}")


def write_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes",
             "CP_WRITE_FAULT", dict(skip="assertion failed: s.write_slots", reply="assertion failed: s.write_slots"))


def check_write_calls(log, item):
    """Compare every slot, line and refresh loan used by the adapter."""
    import json
    roots = lines = refresh = 0
    for line in log.splitlines():
        if not line.startswith("K local writer "):
            continue
        match = re.fullmatch(r"K local writer (\d+) (\d+) (\[.*?\]) (\[.*\])", line)
        if not match:
            raise RuntimeError(f"unreadable writer {line}")
        producer, count = map(int, match.groups()[:2])
        keys, output = map(json.loads, match.groups()[2:])
        if producer == 2:
            pairs = [(r, 4) for r in sorted(set(keys))]
            refresh += len(pairs)
        elif producer == 3:
            pairs = [(k, i+1) for i,k in enumerate(keys)]
            pairs.extend((0, i+1) for i in range(count))
            roots += len(keys)
            lines += count
        else:
            raise RuntimeError(f"unexpected writer {line}")
        if output != [len(pairs), *(n for pair in pairs for n in pair)]:
            raise RuntimeError(f"wrong write callback {line}")
    if not roots or not lines:
        raise RuntimeError(f"missing write callback, saw {roots} slots and {lines} journal lines")
    item.update(local_slots=roots, local_journal=lines, local_refresh=refresh)


def state_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes",
             "CP_STATE_FAULT", dict(skip="skipped state layout", reply="invalid mounted state layout"))


def hook_faults(work, env, records):
    """The original Capture observes a trap and two successful turns."""
    for variant, reason in [("control", None), ("skip", "missing hook conclusion"),
                            ("reply", "wrong hook conclusion")]:
        result = subprocess.run(["./harvest", "--hook-check"], cwd=work / "adapted_session",
                                env=dict(env, CP_HOOK_FAULT=variant), text=True, capture_output=True)
        (work / f"CP_HOOK_FAULT-{variant}.log").write_text(result.stderr)
        if reason is None:
            ok = result.returncode == 0 and result.stdout.count("hook_commit\t145\t") == 3
        else:
            ok = result.returncode != 0 and reason in result.stderr
        entry = dict(command="./harvest --hook-check", fault_variable="CP_HOOK_FAULT", variant=variant,
                     status=result.returncode, exit=int(not ok))
        if reason is not None:
            entry["mutation_refused"] = ok
        records.append(entry)
        print(entry, flush=True)
        if not ok:
            raise RuntimeError(f"hook probe {variant} failed\n{result.stderr[-700:]}")


def before_faults(work, dest, env, records):
    reason = "assertion failed: matches!(failed, Err(ActionError::Core(_)))"
    exercise(work, dest, env, records,
             "state::work_tests::abort_before_settlement_keeps_the_staged_scene_and_slot_private",
             "CP_BEFORE_FAULT", dict(skip=reason, reply=reason),
             location="state_work_tests.rs")


def install_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes",
             "CP_INSTALL_FAULT", dict(skip="left: Some(Number(13.0))"))


def output_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes",
             "CP_OUTPUT_FAULT", dict(skip="left: Some(Number(13.0))", reply="left: Some(Number(0.0))"))


def check_mixed(log, expected, item):
    """Match marker dispatch and every extra payload against the stock hook."""
    import json
    modes = [int(line.split("\t")[6].split(",")[1]) for line in expected.splitlines()
             if line.startswith("mixed_hook\t152\t")]
    rows = [list(map(int, line.split("\t")[6].split(","))) for line in expected.splitlines()
            if line.startswith("mixed_hook\t151\t")]
    calls = re.findall(r"^K run ([67]) (\d+)$", log, re.M)
    batches = re.findall(r"^K marked batch (\[.*\])$", log, re.M)
    answers = re.findall(r"^K evaluated 4294967300 (\d+) (\d+)$", log, re.M)
    if len(modes) != 40 or [(str(m), str((1 << 32) + (4 if m == 7 else 1))) for m in modes] != calls:
        raise RuntimeError(f"mixed hook calls differ {calls}")
    if answers != [("1", "4294967302"), ("0", "4294967303"), ("0", "4294967303")] * 8:
        raise RuntimeError(f"marked completions differ {answers}")
    if len(rows) != 16 or [json.loads(row) for row in batches] != rows:
        raise RuntimeError(f"marked outputs differ {batches}")
    item.update(marker_calls=len(calls), marked_publications=len(batches))


def mixed_faults(work, env, records):
    for variant, reason in [("control", None), ("skip", "marker query count"),
                            ("reply", "wrong marked journal")]:
        result = subprocess.run(["./harvest", "--mixed-check"], cwd=work / "adapted_session",
                                env=dict(env, CP_MIXED_FAULT=variant), text=True, capture_output=True)
        (work / f"CP_MIXED_FAULT-{variant}.log").write_text(result.stderr)
        if reason is None:
            ok = result.returncode == 0 and result.stdout.count("mixed_hook\t") == 56
        else:
            ok = result.returncode != 0 and reason in result.stderr
        entry = dict(command="./harvest --mixed-check", fault_variable="CP_MIXED_FAULT", variant=variant,
                     status=result.returncode, exit=int(not ok))
        if reason is not None:
            entry["mutation_refused"] = ok
        records.append(entry)
        print(entry, flush=True)
        if not ok:
            raise RuntimeError(f"mixed hook probe {variant} failed\n{result.stderr[-700:]}")


def door_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::door_tests::every_capability_entry_refuses_misuse_and_leaves_every_record",
             "CP_DOOR_FAULT", dict(skip="Err(MissingRouter)", reply="Err(Core(ResourceExhausted))"),
             location="state/door_tests.rs")


def finish_faults(work, dest, env, records):
    exercise(work, dest, env, records,
             "state::settings_tests::root_settings_arrive_before_initializers_and_follow_accepted_changes",
             "CP_FINISH_FAULT", dict(skip="Err` value: MissingRouter", reply="left: []"))


def check_scope(log, expected, item):
    """Match the actual mounted call sites, including usize::MAX."""
    calls = re.findall(r"^K active 114 0 (\d+) 1 (\d+)$", log, re.M)
    rows = [line.split("\t") for line in expected.splitlines() if line.startswith("hook_scope\t155\t")]
    wanted = [(row[4].split(",")[1], row[6]) for row in rows]
    if len(calls) != 32 or calls != wanted:
        raise RuntimeError(f"mounted scope attribution differs {calls}")
    item.update(hook_positions=len(calls), largest_hook_position=max(int(pc) for pc, _ in calls))


def curry_faults(work, env, records):
    """The framed action calls choose("bound", "beta") through its caller."""
    for variant, reason in [("control", None), ("skip", "Malformed { pc: 0 }"),
                            ("reply", 'Some("beta:bound")')]:
        result = subprocess.run(["./harvest", "--curry-check"], cwd=work / "adapted_session",
                                env=dict(env, CP_CURRY_FAULT=variant), text=True, capture_output=True)
        (work / f"CP_CURRY_FAULT-{variant}.log").write_text(result.stderr)
        if reason is None:
            ok = result.returncode == 0 and result.stdout.count("forward_bound\t95\t") == 13
        else:
            ok = result.returncode != 0 and reason in result.stderr
        entry = dict(command="./harvest --curry-check", fault_variable="CP_CURRY_FAULT", variant=variant,
                     status=result.returncode, exit=int(not ok))
        if reason is not None:
            entry["mutation_refused"] = ok
        records.append(entry)
        print(entry, flush=True)
        if not ok:
            raise RuntimeError(f"curried argument probe {variant} failed\n{result.stderr[-700:]}")
