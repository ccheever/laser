"""Install the ABI overlay in a private copy, retaining every test byte."""
import os
import re
import shutil
from pathlib import Path

here = Path(__file__).parent

def part(text, start, end, replacement):
    lo = text.index(start)
    hi = text.index(end,lo)
    return text[:lo]+replacement+'\n'+text[hi:]

def install(crate, work):
    src=crate/'src'
    trace=work/'trace'
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    os.environ['AO_TRACE']=str(trace)
    bindings=(work/'abi/origin.rs').read_text()
    # A marker after status validation records one actual call per test
    # thread and entry. Worker names do not count as test coverage.
    def trace_call(match):
        return match[0]+'''
    thread_local! { static RECORDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if !RECORDED.replace(true) {
        let test = std::thread::current();
        let name = test.name().unwrap_or("worker").replace('/', "_");
        let dir = std::path::PathBuf::from(env!("AO_TRACE"));
        std::fs::write(dir.join(format!("{name}--ENTRY")), []).unwrap();
    }'''.replace('ENTRY', match[1])
    bindings,n=re.subn(r'^pub fn ((?:ao_|aa_)\w+)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',trace_call,bindings,flags=re.M)
    assert n
    (src/'k.rs').write_text(bindings)
    with (src/'lib.rs').open('a') as f: f.write('\nmod k;\n')
    (crate/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", env!("AO_LIB"));
    println!("cargo:rustc-link-lib=static=origin");
    println!("cargo:rerun-if-changed={}/liborigin.a", env!("AO_LIB"));
}
''')
    os.environ['AO_LIB']=str(work/'abi')
    host=(src/'host.rs').read_text()
    host=part(host,'pub fn wait_ns(settled:', 'fn off_main(', (here/'wait.rs').read_text())
    (src/'host.rs').write_text(host)
    return trace
