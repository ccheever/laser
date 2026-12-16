"""Instrument successful returns in the generated binding, independent of the overlay."""
from pathlib import Path
import re
import os
import subprocess


registry = set("""gc_registration_new gc_registration_append gc_registration_settings
gc_schema_new gc_schema_decode_args gc_schema_encode_args gc_schema_rebuild gc_schema_resource_slot gc_schema_owner gc_schema_has_cue gc_schema_name gc_schema_kinds gc_schema_columns
gc_schema_check_layouts gc_schema_message gc_registration_supplied_ids""".split())
engine = set("""gc_resource_hash_plan gc_engine_window gc_engine_resource_chunk gc_engine_write gc_engine_denial gc_engine_marks_changed
gc_engine_activity_step gc_engine_marks_changed_pages gc_engine_derived_capability_invalidate""".split())
closed = {"gc_schema_resource_value", "gc_engine_fetch"}
rows = {"gc_schema_kind", "gc_registration_saved_slot", "gc_registration_plan_rows"}


# Faults are injected only into the scratch ABI, after checking the actual
# K return status. Each must change the specified line of caller output.
faults = {
    "gc_registration_new": ("default", "out_ret.hz = 53;"),
    "gc_registration_settings": ("settings", "out_ret.hz = 41;"),
    "gc_registration_append": ("lists", "out_ret.list = u32::MAX;"),
    "gc_registration_supplied_ids": ("supplied", "out_ret = u32::MAX;"),
    "gc_registration_saved_slot": ("saved", "out_ret = u32::MAX;"),
    "gc_schema_kind": ("rows", "out_ret.size = 1 << 40;"),
    "gc_registration_plan_rows": ("rows", "out_ret.code = 2; out_ret.at = 37; out_ret.why = 10;"),
    "gc_schema_message": ("message", "out_ret = 0;"),
    "gc_schema_decode_args": ("decoded", "out_ret.bits ^= 1;"),
    "gc_schema_encode_args": ("encoded", "out_ret = 0;"),
    "gc_schema_rebuild": ("inherited", "out_ret = 0;"),
    "gc_schema_resource_slot": ("schema", "out_ret.kind ^= 1;"),
    "gc_schema_resource_value": ("resource", "out_ret = !out_ret;"),
    "gc_schema_new": ("schema", "out_ret.code = 1;"),
    "gc_schema_check_layouts": ("layout", "out_ret.code = 4; out_ret.first = 0; out_ret.second = 0;"),
    "gc_schema_owner": ("owner", "out_ret = u32::MAX;"),
    "gc_schema_has_cue": ("cue", "out_ret = !out_ret;"),
    "gc_schema_name": ("name", "out_ret = u32::MAX;"),
    "gc_schema_columns": ("kinds", "out_ret = 0;"),
    "gc_schema_kinds": ("kinds", "out_ret.id ^= 1;"),
    "gc_engine_derived_capability_invalidate": ("cost", "out_ret.bytes = 19;"),
    "gc_resource_hash_plan": ("digest", "out_ret.action=2; out_ret.digest=37;"),
    "gc_engine_window": ("change", "out_ret.present = 0;"),
    "gc_engine_fetch": ("fetch", "out_ret = 0;"),
    "gc_engine_marks_changed": ("change", "out_ret = !out_ret;"),
    "gc_engine_marks_changed_pages": ("pages", "out_ret.code = 1; out_ret.end = 7;"),
    "gc_engine_activity_step": ("activity", "out_ret = 0;"),
    "gc_engine_resource_chunk": ("digest", "out_ret ^= 1;"),
    "gc_engine_write": ("door", "out_ret = !out_ret;"),
    "gc_engine_denial": ("door", "out_ret = 1;"),
}
assert set(faults) == registry | engine | rows | closed


def instrument():
    abi = Path("abi/schema.rs").read_text()
    hooks = registry | engine | rows | closed
    # A single direct stderr write per process per binding. This avoids
    # thread-local test capture and the allocation-counted hot paths.
    for name in sorted(hooks):
        start = abi.index("pub fn "+name+"(")
        end = abi.index("\n}",start)
        check = "LaserError::from_status(st)?;"
        after = abi.index(check,start,end)+len(check)
        enter = abi.index("{",start,end)+1
        skip = '''
    use std::sync::atomic::{AtomicBool, Ordering};
    static SEEN: AtomicBool = AtomicBool::new(false);
    if !SEEN.load(Ordering::Relaxed) && std::env::var_os("SCHEMA_SKIP_CALL").as_deref()==Some(std::ffi::OsStr::new("NAME")) {
        std::io::Write::write_all(&mut std::io::stderr(), b"[schema-skip NAME]\\n").unwrap();
        return Err(LaserError::ContractViolation);
    }'''.replace("NAME", name)
        trace = '''
    {
        if !SEEN.load(Ordering::Relaxed) && !SEEN.swap(true, Ordering::Relaxed) {
            std::io::Write::write_fmt(&mut std::io::stderr(), format_args!("[schema-return NAME] {}\\n",std::thread::current().name().unwrap_or(""))).unwrap();
            if std::env::var_os("SCHEMA_ALTER").as_deref()==Some(std::ffi::OsStr::new("NAME")) {
                FAULT
                std::io::Write::write_all(&mut std::io::stderr(), b"[schema-altered NAME]\\n").unwrap();
            }
        }
    }'''.replace("NAME", name).replace("FAULT", faults[name][1])
        if name == "gc_registration_plan_rows":
            # Make the planner undercharge both oversized columns. The
            # original layout still reaches Rust's store in this control.
            skip += """
    let audit = std::env::var_os("SCHEMA_AUDIT_BUDGET");
    let payload = if count > 1 && audit.as_deref() == Some(std::ffi::OsStr::new("lax")) {
        0
    } else { payload };
"""
            trace += """
    if audit.is_some() {
        eprintln!("[schema-plan {} {}] {} {} {} {}", count, remaining,
                  out_ret.code, out_ret.at, out_ret.why, out_ret.written);
    }
"""
        abi = abi[:enter]+skip+abi[enter:after]+trace+abi[after:]
    # The ignored warning uses a private game, so run it independently
    # with the same instrumented ABI as the rest of the original suite.
    start=abi.index("pub fn gc_schema_record(")
    enter=abi.index("{",start)+1
    end=abi.index("\n}",start)
    check="LaserError::from_status(st)?;"
    after=abi.index(check,start,end)+len(check)
    abi=abi[:enter]+"""
    static MODE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let mode=MODE.get_or_init(|| std::env::var("SCHEMA_OBSERVATION").ok()).as_deref();
    if op==4 && mode==Some("skip") {
        eprintln!("[schema-skip gc_schema_record]");
        return Err(LaserError::ContractViolation);
    }
""" + abi[enter:after]+"""
    if op==4 && mode.is_some() {
        eprintln!("[schema-return gc_schema_record]");
        if mode==Some("alter") {
            out_ret.count=count;
            eprintln!("[schema-altered gc_schema_record]");
        }
    }
"""+abi[after:]
    path = Path.cwd()/"observed.rs"
    path.write_text(abi)
    return str(path)


def require(log, required):
    calls = set(re.findall(r"\[schema-return (gc_\w+)\]",log))
    missing = required-calls
    if missing:
        raise RuntimeError("No K return for "+", ".join(sorted(missing)))
    return sorted(calls)


def negative(log, required):
    try:
        require(log, required)
    except RuntimeError as err:
        return str(err)
    raise RuntimeError("Rust fallback passed the K call check")


def skip_entries(log, required, command, cwd):
    # Reuse Cargo's binaries and test names observed in this run. Select
    # a real caller for each binding and force a return before the FFI.
    candidates = {name: [] for name in required}
    binary = None
    for line in log.splitlines():
        test = re.search(r"Running .* \((.*)\)$",line)
        if test:
            binary = test[1]
        match = re.search(r"\[schema-return (gc_\w+)\] (.*)",line)
        if match and match[1] in candidates and binary and match[2]:
            candidates[match[1]].append([binary, "--exact", match[2]])
    failed = []
    for name in sorted(required):
        env = dict(os.environ, SCHEMA_SKIP_CALL=name)
        for args in candidates[name] or [command]:
            assert args, name
            result = subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            if f"[schema-skip {name}]" not in result.stdout:
                continue
            negative(result.stdout,{name})
            failed.append(name)
            break
        else:
            raise RuntimeError(f"No early return observed for {name}")
    return failed


def result_controls(game):
    # This one example needs private observations. Restore the exact
    # adapter surface before Cargo checks the core public API inventory.
    here = Path(__file__).resolve().parent
    lib = game / "core/src/lib.rs"
    example = game / "core/examples/schema_effects.rs"
    original = lib.read_bytes()
    with example.open("xb") as out:
        out.write((here.parent / "effects.rs").read_bytes())
    try:
        lib.write_bytes(original + (here / "observe.rs").read_bytes() + b"""
fn schema_fetch(id: u64, i: u32, rows: u32, mask: &[u64], bytes: &[u8], dst: &mut [u8]) -> u32 {
    crate::gc::gc_engine_fetch(i,i+1,rows,bytes.len() as u32,id,mask,bytes,dst).unwrap()
}
fn schema_bytes<R: Resource + AsRef<[u8]>>(kind: u64, value: &R, dst: &mut [u8]) -> bool {
    crate::gc::gc_schema_resource_value(kind, R::ID, true, value.as_ref(), u32::MAX, dst).unwrap()
}
""")
        return compare_effects(game)
    finally:
        lib.write_bytes(original)
        example.unlink()


def compare_effects(game):
    command = ["cargo", "run", "--offline", "--locked", "-p", "exact-game-core", "--example", "schema_effects"]
    stock = Path("effects-stock.log").read_text()

    def run(name="", discard=False):
        env = os.environ.copy()
        if name:
            env["SCHEMA_ALTER"] = name
        if discard:
            env["SCHEMA_DISCARD"] = name
        probe = subprocess.run(command, cwd=game, env=env, text=True,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        log = "effects-" + ("discard-" if discard else "") + (name or "normal") + ".log"
        Path(log).write_text(probe.stderr+probe.stdout)
        if probe.returncode:
            raise RuntimeError((log, probe.stderr[-1600:]))
        if discard:
            assert f"[schema-discard {name}]" in probe.stderr, log
        if name:
            require(probe.stderr, {name})
            assert f"[schema-altered {name}]" in probe.stderr, log
        else:
            require(probe.stderr, set(faults))
        return probe.stdout

    def result(name, output):
        label = faults[name][0]+" "
        def line(text):
            return next(row for row in text.splitlines() if row.startswith(label))
        before, after = line(stock), line(output)
        if before == after:
            raise RuntimeError(f"Unused K answer for {name}: {before}")
        return [before, after]

    normal = run()
    assert normal == stock, (normal, stock)
    skipped = skip_entries(Path("effects-normal.log").read_text(), closed, command, game)
    changed = {name: result(name, run(name)) for name in sorted(faults)}
    # In a second build each fault invokes K, discards the changed
    # value and returns the pinned Rust body. The result check must
    # reject it even with a genuine successful K return marker.
    refused = {}
    from fallback import fallbacks
    with fallbacks(game, faults):
        for name in sorted(faults):
            ignored = run(name, discard=True)
            assert ignored == stock, (name,ignored,stock)
            try:
                result(name, ignored)
            except RuntimeError as err:
                refused[name] = str(err)
            else:
                raise RuntimeError(f"Unused {name} passed the result check")
    assert set(refused)==set(faults)
    return dict(changed=changed,closed_skipped=skipped,discard_refused=refused,
                entries=len(faults),fallbacks_refused=len(refused))


def compare_readers(command, game):
    from itertools import zip_longest
    for name,args in [("stock", [str(Path.cwd()/"stock"), "--runs"]),
                      ("adapter", command+["--", "--runs"])]:
        with Path(name+"-runs.log").open("wb") as out, Path(name+"-runs.err").open("wb") as err:
            subprocess.run(args,cwd=game,stdout=out,stderr=err,check=True)
    require(Path("adapter-runs.err").read_text(), rows)
    accepted = refused = 0
    with Path("stock-runs.log").open("rb") as stock, Path("adapter-runs.log").open("rb") as adapter:
        for i,(expected, actual) in enumerate(zip_longest(stock, adapter)):
            if actual != expected:
                raise RuntimeError(f"custom reader input {i}: stock {expected!r}, adapter {actual!r}")
            if expected.startswith(b"Ok("):
                accepted += 1
            else:
                assert expected.startswith(b"Err(")
                refused += 1
    assert accepted and refused and accepted + refused >= 1_000_000
    print("Custom saved runs",accepted,refused,flush=True)
    return dict(accepted=accepted,refused=refused)


def budget_results(log, stock):
    # The limits oracle emits count and byte length for the dedicated
    # table-budget cases. Observe K independently before store decoding.
    plans = {}
    for count, size, code, at, why, written in re.findall(
            r"\[schema-plan (\d+) (\d+)\] (\d+) (\d+) (\d+) (\d+)", log):
        plans.setdefault((count, size), []).append(list(map(int, (code, at, why, written))))
    results = {}
    for count, size, answer in re.findall(r"^(\d+) (\d+) (.+)$", stock, re.M):
        key = count + " " + size
        if answer == f"Ok({size})":
            expected = [0, 0, 0, 12]
        else:
            error = re.fullmatch(r'Err\(Invalid \{ at: (\d+), what: "table allocation exceeds remaining input budget" \}\)', answer)
            assert error, answer
            expected = [2, int(error[1]), 10, 0]
        observed = plans[(count, size)]
        assert len(observed) == 1, (key, observed)
        results[key] = (expected, observed[0])
    assert {expected[0] for expected, _ in results.values()} == {0, 2}
    return results
