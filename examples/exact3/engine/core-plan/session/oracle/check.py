"""Rebuild the session group and compare it with real Exact3 sessions."""
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

from inputs import generated, harvest
from mutations import EDITS
from source import implementation, tests, portable, unit_declarations
sys.path.insert(0, str(Path("../oracle").resolve()))
from pins import pins
import parity_report
from schema import imported_owner

ROOT = Path.cwd()
RUST = Path(os.environ["RUST_TREE"]).resolve()
TARGET = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
TARGET.mkdir(parents=True, exist_ok=True)
WORK = Path(tempfile.mkdtemp(dir=TARGET, prefix="cp_session_"))
os.environ.update(TMPDIR=str(WORK), CP_FIXTURES=str(WORK))
LASER = os.environ["LASER"]
evidence = dict(**pins(RUST, LASER), rungs={"1": [], "2": [], "3": []})


def run(rung, *cmd, cwd=WORK, seed=None, wrapper=None, **details):
    parity = cmd[:2] == (LASER, "test")
    if parity:
        cmd = parity_report.command(LASER, cmd[2])
    env = os.environ.copy()
    if wrapper:
        env.update(CP_INNER_WRAPPER=env.get("RUSTC_WORKSPACE_WRAPPER", ""), RUSTC_WORKSPACE_WRAPPER=str(wrapper))
        details["configuration"] = "exact_host_appkit"
    proc = subprocess.run(cmd, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    description = shlex.join(list(map(str, cmd))).replace(os.environ["CARGO_TARGET_DIR"], str(TARGET))
    for src, name in [(LASER, "LASER"), (WORK, "BUILD"), (TARGET, "CARGO_TARGET_DIR"), (RUST, "RUST_TREE")]:
        description = description.replace(str(src), "$" + name)
    entry = dict(command=description, cwd="$BUILD" if cwd == WORK else "$RUST_TREE",
                 exit=proc.returncode, **details)
    evidence["rungs"][str(rung)].append(entry)
    output = proc.stdout
    lean = re.search(r"(\d+)/(\d+) sites Lean-certified|LEAN (\d+)/(\d+)", output)
    if lean:
        good, total = [int(x) for x in lean.groups() if x]
        entry.update(lean_approved=good, lean_residual=total-good)
    result = re.search(r"(\d+)/(\d+) passed", output)
    if parity:
        passed, total = parity_report.counts(output, proc.returncode, cwd, cmd[2])
        entry.update(passed=passed, tests=total, test_report_version=2)
        print(f"{cmd[2]} {passed}/{total} passed", flush=True)
    elif result:
        entry.update(passed=int(result[1]), tests=int(result[2]))
        print(output.strip().splitlines()[-1], flush=True)
    if seed:
        entry.update(seed=seed, mutation_refused=bool(parity and proc.returncode == 1 and passed < total))
    if not (entry["mutation_refused"] if seed else proc.returncode == 0):
        (WORK / "failed-command.log").write_text(output)
        print(output[:1600], output[-800:] if len(output) > 1600 else "")
        raise RuntimeError(description)
    return output


def main():
    if sys.argv[1:] == ["turns"]:
        from turn_checks import check
        return check(run, LASER, WORK, evidence)
    data = harvest(run, RUST, WORK)
    if data != Path("oracle/vectors.tsv").read_text():
        raise ValueError("pinned session vectors changed")
    source = implementation()
    suite, count = tests(data)
    for name in ["types.lsrk", "clock.lsrk"]:
        shutil.copyfile(Path(".." if name == "types.lsrk" else ".") / name, WORK / name)
    (WORK / "turns.lsrk").write_text("\n".join(unit_declarations()) + "\n" + Path("turns.lsrk").read_text())
    run(1, LASER, "build", "clock.lsrk", "--release", "--lean", "--emit-abi", "clock", "--static-lib", "clock/libclock.a")
    from source import timer_owner
    (WORK / "timer.lsrk").write_text(timer_owner())
    run(1, LASER, "build", "timer.lsrk", "--release", "--lean", "--owner", "CpTimerStore",
        "--symbol-prefix", "cpt_", "--emit-abi", "timer_abi", "--static-lib", "timer_abi/libtimer.a")
    from source import live_owner
    (WORK / "live.lsrk").write_text(live_owner())
    run(1, LASER, "build", "live.lsrk", "--release", "--lean", "--owner", "CpLiveStore",
        "--symbol-prefix", "cpl_", "--emit-abi", "live_abi", "--static-lib", "live_abi/liblive.a")
    (WORK / "session.lsrk").write_text(imported_owner(source, Path("../types.lsrk")) + Path("owner.lsrk").read_text())
    run(1, LASER, "build", "session.lsrk", "--release", "--lean", "--owner", "CpSession",
        "--emit-abi", "abi", "--static-lib", "abi/libsession.a")
    (math_numbers, ranges, invalid_ranges, formatted, invalid_digits, fresh_calls, path_rejections, fresh_bytes, call_bodies, list_calls, negative_zeros, hits_at, misses_at, emit_bodies, calls, emit_args, emit_bytes, command_steps, prepended, appended, drain_all, drain_name, drain_predicate, loaned, pool_steps, pool_clears, pool_rejections, pool_updates, pool_inserts, pool_retries, pool_bytes, prefix_steps, clears, replacements, submitted, prefixes, rows_seen, active_steps, starts, ends, sites, stores, untracked, record_bodies, constructed, record_bytes, value_bodies, value_pairs, emitted_bytes, regions, hits, loans, repeated_clock, skipped_outer, retained_rows, whole, requests, popped, duplicates, deferred, preparations, gates, books, probes, styles, effects, answers, paginated, owed, delivered, paged, members, url_valid, normalized, redirects, keep_cmd, resolve_cmd, refuse_cmd, discard_cmd, same, different, private_cells, long_lists, *forward, parents, windowed, pairs, equal_pairs, page_cases, multi_page, mixed_pages, dimensions, rejected, partitions, mixed, held, resized, retained, callbacks, combined, batches, routed, writes, derives, replies, inspected, refresh, keep, reads, ignored, selected, skipped,
     literals, expressions, total, valid, mismatch, nonfinite, invalid) = generated(run, RUST, WORK)
    if (math_numbers,ranges,invalid_ranges)!=(800_000,175_000,25_000):
        raise ValueError("incomplete arithmetic and range comparison")
    evidence["rungs"]["2"][-1].update(math_numbers=math_numbers, ranges=ranges,
        invalid_ranges=invalid_ranges, math_seed="da7a55c01508")
    if (formatted,invalid_digits)!=(540_000,60_000):
        raise ValueError("incomplete decimal and string comparison")
    evidence["rungs"]["2"][-1].update(formatted=formatted, invalid_digits=invalid_digits)
    if fresh_calls+path_rejections!=1_050_000 or min(fresh_calls,path_rejections,fresh_bytes)<=0:
        raise ValueError("incomplete text and list comparison")
    evidence["rungs"]["2"][-1].update(fresh_calls=fresh_calls, path_rejections=path_rejections,
        fresh_bytes=fresh_bytes, fresh_seed="da7a55c01507")
    if (call_bodies,list_calls,hits_at+misses_at)!=(1_000_000,100_000,200_000) or min(negative_zeros, misses_at)<=0 or hits_at<100_000:
        raise ValueError("incomplete action call comparison")
    evidence["rungs"]["2"][-1].update(call_bodies=call_bodies, list_calls=list_calls,
        negative_zeros=negative_zeros, index_hits=hits_at, index_misses=misses_at, call_seed="da7a55c01506")
    if (emit_bodies,calls,emit_args)!=(1_000_000,2_000_000,2_000_000) or emit_bytes<=10_000_000:
        raise ValueError("incomplete command instruction comparison")
    evidence["rungs"]["2"][-1].update(emit_bodies=emit_bodies, emit_calls=calls, emit_args=emit_args,
        emit_bytes=emit_bytes, emit_seed="da7a55c01505")
    if command_steps!=1_000_000 or min(prepended,appended,drain_all,drain_name,drain_predicate,loaned)<=0:
        raise ValueError("incomplete command payload comparison")
    evidence["rungs"]["2"][-1].update(command_steps=command_steps, prepended=prepended, appended=appended,
        command_drains=[drain_all, drain_name, drain_predicate], loaned=loaned, command_seed="da7a55c01504")
    if pool_steps!=1_000_000 or min(pool_clears,pool_rejections,pool_updates,pool_inserts,pool_retries,pool_bytes)<=0:
        raise ValueError("incomplete pooled value comparison")
    evidence["rungs"]["2"][-1].update(pool_steps=pool_steps, pool_clears=pool_clears, pool_rejections=pool_rejections,
        pool_updates=pool_updates, pool_inserts=pool_inserts, pool_retries=pool_retries, pool_bytes=pool_bytes,
        pool_seed="da7a55c01503")
    if prefix_steps!=1_000_000 or min(clears,replacements,submitted,prefixes,rows_seen)<=0:
        raise ValueError("incomplete pending prefix comparison")
    evidence["rungs"]["2"][-1].update(prefix_steps=prefix_steps, cleared=clears, replaced=replacements,
        submitted=submitted, prefixes=prefixes, pending_values=rows_seen, prefix_seed="da7a55c01501")
    if active_steps!=1_000_000 or min(starts, ends, sites, stores, untracked)<=0 or starts-ends not in (0,1):
        raise ValueError("incomplete active action comparison")
    evidence["rungs"]["2"][-1].update(active_steps=active_steps, starts=starts, ends=ends,
        sites=sites, stores=stores, untracked=untracked, active_seed="da7a55c01500")
    if record_bodies!=1_000_000 or constructed!=1_500_000 or record_bytes<=5*constructed:
        raise ValueError("incomplete record construction comparison")
    evidence["rungs"]["2"][-1].update(record_bodies=record_bodies, constructed=constructed,
        record_bytes=record_bytes, record_seed="da7a55c01502")
    if value_bodies!=1_000_000 or value_pairs!=500_000 or emitted_bytes<=value_bodies:
        raise ValueError("incomplete action value comparison")
    evidence["rungs"]["2"][-1].update(value_bodies=value_bodies, value_pairs=value_pairs,
        emitted_bytes=emitted_bytes, value_seed="da7a55c014ff")
    if regions!=1_000_000 or min(hits, loans, repeated_clock, skipped_outer, retained_rows, whole)<=0 or skipped_outer+retained_rows+whole!=regions:
        raise ValueError("incomplete region work")
    evidence["rungs"]["2"][-1].update(regions=regions, reader_hits=hits, loans=loans,
        repeated_clock=repeated_clock, render=[skipped_outer, retained_rows, whole], region_seed="da7a55c014fe")
    if requests < 1_000_000 or min(popped, duplicates, deferred) <= 0:
        raise ValueError("incomplete binding queue")
    evidence["rungs"]["2"][-1].update(agenda_calls=requests, popped=popped, duplicates=duplicates,
                                     agenda_deferred=deferred, agenda_seed="da7a55c014fd")
    counts = [gates, books, probes, styles, effects]
    if preparations != 1_000_000 or not all(0 < n < preparations for n in counts):
        raise ValueError("incomplete effect staging")
    evidence["rungs"]["2"][-1].update(preparations=preparations, preparation_counts=counts, effects_seed="da7a55c014fc")
    if answers != 1_000_000 or min(paginated, owed, delivered, paged, members) <= 0:
        raise ValueError("incomplete resource and member ordering")
    evidence["rungs"]["2"][-1].update(answers=answers, paginated=paginated, answer_calls=[owed, delivered, paged, members], answer_seed="da7a55c014fb")
    if not 0 < redirects <= normalized <= url_valid < 1_000_000:
        raise ValueError("incomplete URL comparison")
    commands = [keep_cmd, resolve_cmd, refuse_cmd, discard_cmd]
    if min(commands) <= 0 or sum(commands) != 1_000_000:
        raise ValueError("incomplete window command comparison")
    evidence["rungs"]["2"][-1].update(url_valid=url_valid, normalized=normalized, redirects=redirects, window_commands=commands, url_seed="da7a55c014fa")
    if same + different + private_cells != 1_000_000 or min(same, different, private_cells, long_lists) <= 0:
        raise ValueError("incomplete written slot comparison")
    evidence["rungs"]["2"][-1].update(unchanged=same, changed=different, private_cells=private_cells, long_lists=long_lists, written_seed="da7a55c014f9")
    if len(forward) != 6 or min(forward) == 0 or sum(forward) != 1_000_000:
        raise ValueError("incomplete frame comparison")
    evidence["rungs"]["2"][-1].update(frame_outcomes=forward, frame_seed="da7a55c014f8")
    if parents != 1_000_000 or not 0 < windowed < parents:
        raise ValueError("incomplete window parent comparison")
    evidence["rungs"]["2"][-1].update(parent_cases=parents, windowed=windowed, parent_seed="da7a55c014f7")
    if pairs != 1_000_000 or not 0 < equal_pairs < pairs:
        raise ValueError("incomplete structural comparison")
    evidence["rungs"]["2"][-1].update(pairs=pairs, equal_pairs=equal_pairs, pair_seed="da7a55c014f6")
    if page_cases != 1_000_000 or not 0 < mixed_pages < multi_page:
        raise ValueError("incomplete list window comparison")
    evidence["rungs"]["2"][-1].update(number_lists=page_cases, multiple_pages=multi_page, mixed_pages=mixed_pages, page_seed="da7a55c014f5")
    if dimensions != 1_000_000 or not 0 < rejected < dimensions:
        raise ValueError("incomplete dimension comparison")
    evidence["rungs"]["2"][-1].update(dimensions=dimensions, rejected_dimensions=rejected, dimension_seed="da7a55c014f4")
    if partitions != 1_000_000 or min(mixed, held) == 0:
        raise ValueError("incomplete guarded boot comparison")
    evidence["rungs"]["2"][-1].update(boot_partitions=partitions, mixed=mixed, deferred=held, boot_seed="da7a55c014f3")
    if resized + retained != 1_000_000 or min(resized, retained) == 0:
        raise ValueError("incomplete viewport comparison")
    evidence["rungs"]["2"][-1].update(viewport_changes=resized, viewport_unchanged=retained, viewport_seed="da7a55c014f2")
    if callbacks != 1_000_000 or combined == 0:
        raise ValueError("incomplete callback or demand comparison")
    evidence["rungs"]["2"][-1].update(callbacks=callbacks, demands_combined=combined, callback_seed="da7a55c014f1")
    if batches != 1_000_004 or not 0 < routed < batches:
        raise ValueError("incomplete fold comparison")
    evidence["rungs"]["2"][-1].update(batches=batches, routed=routed, fold_seed="da7a55c014f0")
    if min(writes, derives, replies) < 1_000_000 or inspected == 0:
        raise ValueError("incomplete settlement comparison")
    evidence["rungs"]["2"][-1].update(writes=writes, derives=derives, replies=replies, inspected=inspected)
    if refresh + keep < 1_000_000 or min(refresh, keep) <= 0:
        raise ValueError("incomplete terminal comparison")
    evidence["rungs"]["2"][-1].update(terminal_refresh=refresh, terminal_skip=keep)
    if reads + ignored < 1_000_000 or min(reads, ignored) <= 0:
        raise ValueError("incomplete window comparison")
    evidence["rungs"]["2"][-1].update(window_refresh=reads, window_skip=ignored)
    if min(selected, skipped, literals, expressions) <= 0 or min(selected + skipped, literals + expressions) < 1_000_000:
        raise ValueError("incomplete canvas comparison")
    evidence["rungs"]["2"][-1].update(selected_drawers=selected, skipped_drawers=skipped,
                                      literals=literals, expressions=expressions)
    if total < 1_000_000 or valid + mismatch + nonfinite != total or min(valid, mismatch, nonfinite, invalid) <= 0:
        raise ValueError("incomplete parameter comparison")
    evidence["rungs"]["2"][-1].update(generated=total, accepted=valid, type_errors=mismatch,
                                      nonfinite=nonfinite, malformed=invalid, seed="a6c017aa7018")
    (WORK / "trace.lsrk").write_text(source + suite)
    if "LEAN CHECKED" not in run(1, LASER, "verify", "trace.lsrk", "--lean"):
        raise ValueError("session verification missing")
    from source import private_tests
    private = len(re.findall(r"^pub fn test_", private_tests(), re.M))
    provider_tests = re.findall(r"^pub fn (test_\w+)\(", source, re.M)
    total_tests = count + private + len(provider_tests)
    run(2, LASER, "test", "trace.lsrk", traces=count, operations=len(data.splitlines()),
        private=private, provider_tests=provider_tests)
    result = evidence["rungs"]["2"][-1]
    if result.get("passed") != total_tests or result.get("tests") != total_tests:
        raise ValueError("missing session replay results")
    wasm, vectors = portable(data)
    (WORK / "portable.lsrk").write_text(wasm)
    shutil.copyfile("../oracle/wasm.js", WORK / "wasm.js")
    run(1, LASER, "build", "portable.lsrk", "--release", "--lean", "--target=wasm32", "-o", "portable.wasm")
    run(1, LASER, "build", "trace.lsrk", "--release", "--lean", "--target=wasm32", "--wasm-ld-arg=-zstack-size=262144", "-o", "trace.wasm")
    run(2, "node", "wasm.js", "trace.wasm", "--suite", "trace.lsrk", str(total_tests),
        target="wasm32", operations=len(data.splitlines()), traces=count, private=private, provider_tests=provider_tests)
    run(2, "node", "wasm.js", "portable.wasm", "test_cp_portable", vectors=vectors)
    if sys.argv[1:] == ["replay"]:
        return
    for seed, (original, mutated) in EDITS.items():
        if source.count(original) != 1:
            raise ValueError(seed)
        path = WORK / f"mut_{seed}.lsrk"
        path.write_text(source.replace(original, mutated) + suite)
        run(2, LASER, "test", path.name, seed=seed)


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print("Build retained at", WORK)
        evidence["failure"] = str(exc)
        raise
    else:
        shutil.rmtree(WORK)
    finally:
        path = Path("evidence.json")
        if sys.argv[1:] == ["turns"]:
            path = Path("turns-evidence.json")
        if sys.argv[1:] == ["replay"]:
            path = Path("replay-evidence.json")
            evidence["scope"] = "session replay only, excludes mutations and integration"
        path.write_text(json.dumps(evidence, indent=2) + "\n")
