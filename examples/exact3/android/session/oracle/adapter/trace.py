from pathlib import Path
import re
from .behavior import inject
def trace(src,work,owner=False,codec=False,prefix=""):
    # Each test thread records its first successful return from each K
    # entry. Unnamed engine threads have their own trace and earn no
    # per-case credit. Only the scratch bindings are instrumented.
    names=set()
    def hit(m):
        name=prefix+m[1]
        names.add(name)
        return m[0]+inject(name)+f'''
    std::thread_local! {{ static SEEN:std::cell::Cell<bool>=const{{std::cell::Cell::new(false)}}; }}
    if SEEN.with(|s| !s.replace(true)) {{
        if let Some(path)=std::env::var_os("ANDROID_TRACE") {{
            use std::io::Write;
            let mut log=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            let line=format!("{{}}\\t{name}\\n",std::thread::current().name().unwrap_or("<thread>"));
            log.write_all(line.as_bytes()).unwrap();
        }}
    }}'''
    if prefix:
        text=re.sub(r'pub fn r#(\w+)\(.*?\n(?:        [^\n]*\n)*?        status\(\(pair >> 32\) as u32\)\?;',hit,src.read_text())
        assert names
        path=src.with_name('traced_'+src.name)
        path.write_text(text)
        return path
    if owner:
        text=re.sub(r'pub fn r#(copy|length|retain)\(.*?\n(?:        [^\n]*\n)*?        status\(\(pair >> 32\) as u32\)\?;',hit,src.read_text())
        assert names=={'copy','retain','length'}
        path=work/'appabi/traced_app.rs'
        path.write_text(text)
        return path
    text=re.sub(r'pub fn ((?:and_|del_|plan_adapter_|vector_decode_runtime|ew_)\w*)\([^\n]*?\) -> Result<[^\n]+\{\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',hit,src.read_text())
    if codec:
        assert 'plan_adapter_decode' in names
        path=work/'plan/traced_codec.rs'
        path.write_text(text)
        return path
    assert {'and_step','and_range','and_input','vector_decode_runtime','ew_step'}<=names,names
    path=work/'abi/traced.rs'
    path.write_text(text)
    return path
