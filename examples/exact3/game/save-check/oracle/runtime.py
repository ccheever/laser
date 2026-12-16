"""Instrument successful FFI returns in scratch only. Avoid Rust allocations in the sampler."""
from pathlib import Path
import json
import os
import re

# The environment stays immutable in each test process. Both calls are
# POSIX primitives, with a nul-terminated key and a static byte string.
HOOK = r'''
#[cfg(not(target_arch = "wasm32"))]
fn audit_select(key: &[u8],name: &[u8]) -> bool {
    unsafe extern "C" { fn getenv(key: *const u8) -> *const std::ffi::c_char; }
    let p = unsafe { getenv(key.as_ptr()) };
    !p.is_null() && unsafe { std::ffi::CStr::from_ptr(p).to_bytes() == name }
}
#[cfg(not(target_arch = "wasm32"))]
fn audit_note(msg: &[u8]) {
    unsafe extern "C" { fn write(fd: i32, buf: *const std::ffi::c_void, n: usize) -> isize; }
    unsafe { write(2, msg.as_ptr().cast(), msg.len()); }
}
'''

def instrument(work, required, *, challenge=False):
    changes = json.loads(Path("oracle/changes.json").read_text()) if challenge else {}
    if challenge:
        assert set(required) <= changes.keys()

    src = (work/"abi/port.rs").read_text()
    for name in required:
        head = src.index("pub fn "+name+"(")
        start = src.index("{", head)+1
        end = src.index("\n}", start)
        mark = "LaserError::from_status(st)?;"
        body = src[start:end]
        assert body.count(mark) == 1 and ("laser_"+name+"(") in body, name
        before = f'''
    #[cfg(not(target_arch = "wasm32"))]
    if super::audit_select(b"PORT_SKIP_ENTRY\\0",b"{name}") {{
        super::audit_note(b"@skip={name}\\n");
        return Err(LaserError::ContractViolation);
    }}
'''
        after = f'''
    #[cfg(not(target_arch = "wasm32"))]
    {{
        static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !ONCE.swap(true, std::sync::atomic::Ordering::Relaxed) {{
            super::audit_note(b"@done={name}\\n");
        }}
    }}'''
        if name in changes:
            after += f"""
    #[cfg(not(target_arch = "wasm32"))]
    if super::audit_select(b"PORT_CHANGE_ENTRY\\0",b"{name}") {{
        static CHANGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !CHANGED.swap(true, std::sync::atomic::Ordering::Relaxed) {{
            super::audit_note(b"@changed={name}\\n");
        }}
        {changes[name]}
    }}"""
        src = src[:start]+before+body.replace(mark,mark+after)+src[end:]
    path = work/"trace.rs"
    path.write_text(HOOK+src)
    os.environ["PORT_ABI"] = str(path)
    os.environ.pop("PORT_SKIP_ENTRY", None)
    os.environ.pop("PORT_CHANGE_ENTRY", None)
    os.environ.pop("PORT_RETURN_STOCK", None)

def hits(output):
    return set(re.findall(r"@done=(\w+)",output))

def observe(output, cwd, binaries):
    sections = re.split(r"(?m)^\s*Running (.*?) \((.*?)\)\s*$", output)
    for i in range(1,len(sections),3):
        case, exe, log = sections[i:i+3]
        for name in hits(log):
            binaries.setdefault(name, (case,Path(exe),cwd))

def require(names, output):
    missing = set(names) - hits(output)
    if missing:
        raise AssertionError("missing completed K calls: "+str(sorted(missing)))

def controls(run, required, binaries):
    assert set(required) <= binaries.keys(), sorted(set(required)-binaries.keys())
    rejected = {}
    for name in required:
        case, exe, cwd = binaries[name]
        # Use the same binary as the positive test. Return before this
        # operation alone. Even a caught panic must fail the call gate.
        os.environ["PORT_SKIP_ENTRY"] = name
        try:
            r = run(exe, "--test-threads=1", cwd=cwd, allow=True)
        finally:
            os.environ.pop("PORT_SKIP_ENTRY")
        assert "@skip="+name+"\n" in r.stdout, (name, r.stdout[-500:])
        assert r.returncode != 0, (name, "skipping K still passed", r.stdout[-500:])
        try:
            require([name],r.stdout)
        except AssertionError:
            rejected[name] = dict(test=case, exit=r.returncode)
        else:
            raise AssertionError("accepted skipped entry "+name)
    return rejected
