"""Instrument successful returns in the generated binding, independent of the overlay."""
from pathlib import Path
import re
import os
import subprocess

registry = set("""gc_registration_new gc_registration_append gc_registration_settings
gc_schema_new gc_schema_owner gc_schema_has_cue gc_schema_name gc_schema_kinds
gc_schema_check_layouts gc_schema_message""".split())
engine = set("""gc_engine_write gc_engine_denial gc_engine_marks_changed
gc_engine_activity_step gc_engine_marks_changed_pages gc_engine_derived_capability_invalidate""".split())
rows = {"gc_registration_saved_slot", "gc_registration_read_rows"}


def instrument():
    abi = Path("abi/schema.rs").read_text()
    hooks = registry | engine | rows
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
        }
    }'''.replace("NAME", name)
        abi = abi[:enter]+skip+abi[enter:after]+trace+abi[after:]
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
