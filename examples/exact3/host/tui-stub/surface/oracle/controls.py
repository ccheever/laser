"""Apply the call checks to generated host methods as well as scalar ABI calls."""
import os
from pathlib import Path
import re
import subprocess
import audit


def owner(tmp, module):
    binding = tmp / (module+".rs")
    code = binding.read_text()
    names = set()

    def mark(match):
        name = module+"_"+match[2]
        names.add(name)
        return match[1]+f"""
        if std::env::var("TUI_BYPASS").as_deref()==Ok("{name}") {{
            let dir=std::env::var_os("TUI_CALLS").unwrap();
            std::fs::write(std::path::Path::new(&dir).join("bypassed"),b"{name}").unwrap();
            return Ok(Default::default());
        }}
""" + match[3] + f"""
        static ONCE: std::sync::Once=std::sync::Once::new();
        ONCE.call_once(|| {{
            let dir=std::env::var_os("TUI_CALLS").unwrap();
            std::fs::write(std::path::Path::new(&dir).join("{name}"),b"returned").unwrap();
        }});
        if std::env::var("TUI_SUBSTITUTE").as_deref()==Ok("{name}") {{
            let dir=std::env::var_os("TUI_CALLS").unwrap();
            std::fs::write(std::path::Path::new(&dir).join("substituted"),b"{name}").unwrap();
            return Ok(Default::default());
        }}"""
    pattern = r"(    pub fn r#(\w+)\([^\n]+?\{\n)((?:[^\n]*\n)*?        status\(\(pair >> 32\) as u32\)\?;)"
    code, count = re.subn(pattern, mark, code)
    assert count == len(names) == code.count("pub fn r#") > 0
    binding.write_text(code)
    return names


def substitute(tmp, expected, answers):
    exe = Path(os.environ["CARGO_TARGET_DIR"]) / "debug/examples/harvest"
    refused = {}
    for name in sorted(expected):
        audit.start(tmp)
        p = subprocess.run([exe], text=True, capture_output=True, timeout=30,
                           env=dict(os.environ, TUI_SUBSTITUTE=name))
        marker = tmp/"calls/substituted"
        assert marker.is_file(), (name,p.returncode,p.stderr[-2000:],audit.observe(tmp))
        assert marker.read_text() == name
        assert name in audit.observe(tmp)
        # A marker alone would accept a shim that discards K's answer.
        assert p.returncode or p.stdout != answers, f"unused return from {name}"
        refused[name] = "process failure" if p.returncode else "answer mismatch"
    return dict(refused=len(refused), results=refused)


# The control binary includes unchanged copies of the Rust modules. Select
# one entry per process. Even a successful K call before the stock return
# must not satisfy the per-entry trace.
def public_entries(src, tmp):
    import shutil
    entries = set()
    for module in ["surface_js", "wire"]:
        stock = Path(os.environ["RUST_TREE"])/"host/tui-stub/src"/(module+".rs")
        shutil.copyfile(stock,src/("stock_"+module+".rs"))
        path = src/(module+".rs")
        def wrap(m):
            name = m[2]
            entries.add(name)
            args = ", ".join(re.findall(r"(?:^|,)\s*(\w+)\s*:",m[3]))
            return m[1]+f'''
    let _trace = crate::entry_trace::begin("{name}");
    if std::env::var("TUI_STOCK").as_deref()==Ok("{name}") {{
        let _ = crate::tui_abi::ffi::tui_surface_mount(0.0, &mut [0]).unwrap();
        let answer=crate::stock_{module}::{name}({args});
        let dir=std::env::var_os("TUI_TRACE").unwrap();
        std::fs::write(std::path::Path::new(&dir).join("stock"),b"{name}").unwrap();
        return answer;
    }}
'''
        code, count = re.subn(r"(^pub fn (\w+)\(([^{}]*?)\)\s*(?:->[^{}]+)?\s*\{)",wrap,path.read_text(),flags=re.M)
        assert count == len(re.findall(r"^pub fn ",stock.read_text(),re.M)), module
        path.write_text(code)
    with (src/"lib.rs").open("a") as out:
        out.write("""
mod stock_wire;
mod stock_surface_js;
mod entry_trace {
    use std::cell::Cell;
    thread_local! { static ACTIVE: Cell<&'static str> = const { Cell::new("") }; }
    pub struct Scope(&'static str);
    impl Drop for Scope {
        fn drop(&mut self) { ACTIVE.set(self.0); }
    }
    pub fn begin(name:&'static str)->Scope { Scope(ACTIVE.replace(name)) }
    pub fn returned(binding:&str)->bool {
        let entry=ACTIVE.get();
        if entry.is_empty() {return false;}
        let dir=std::env::var_os("TUI_TRACE").unwrap();
        let file=std::path::Path::new(&dir).join(format!("{entry}.{binding}"));
        if !file.exists() { std::fs::write(file,b"returned").unwrap(); }
        std::env::var("TUI_POISON").as_deref()==Ok(entry)
    }
}
""")
    for module in ["joined", "registry", "transport", "messages"]:
        path = tmp/(module+".rs")
        code = path.read_text()
        def add(m):
            return f'if crate::entry_trace::returned("{m[2]}") {{ return Ok(Default::default()); }}\n'+m[1]
        pattern = r'(static ONCE: std::sync::Once=.*?\.join\("(\w+)"\),b"returned".*?\}\);)'
        code, n = re.subn(pattern,add,code,flags=re.S)
        assert n == code.count("static ONCE:") > 0
        path.write_text(code)
    return entries


def public_controls(tmp, entries, answers, cargo):
    import shutil
    trace = tmp/"entry_trace"
    os.environ["TUI_TRACE"] = str(trace)
    def reset():
        shutil.rmtree(trace,ignore_errors=True)
        trace.mkdir()
        audit.start(tmp)
    def seen():
        return {name:sorted(p.suffix[1:] for p in trace.glob(name+".*")) for name in sorted(entries)}
    reset()
    assert cargo("run","--quiet","--example","harvest") == answers
    required = seen()
    assert all(v and v != ["tui_surface_mount"] for v in required.values()), required
    exe = Path(os.environ["CARGO_TARGET_DIR"]) / "debug/examples/harvest"
    refused = []
    stock_returns = {}
    for name in sorted(entries):
        reset()
        p = subprocess.run([exe], capture_output=True, timeout=30, env=dict(os.environ,TUI_STOCK=name))
        assert (trace/"stock").read_text()==name, (name,p.returncode,p.stderr[-1000:])
        observed = seen()[name]
        stock_returns[name] = dict(calls=observed,exit=p.returncode,same_output=p.stdout==answers.encode())
        assert observed == ["tui_surface_mount"] and observed != required[name], (name,observed)
        reset()
        poisoned = subprocess.run([exe], capture_output=True, text=True, timeout=30,
                                  env=dict(os.environ,TUI_POISON=name))
        assert seen()[name] and (poisoned.returncode or poisoned.stdout!=answers), name
        refused.append(name)
    return dict(entries=len(entries),refused=len(refused),poisoned=len(refused),required=required,stock_returns=stock_returns)
