"""Bind private Rust signatures only inside the scratch overlay."""
import os, re, shutil
from pathlib import Path

def replace(path, start, stop, body):
    text=path.read_text()
    i=text.index(start)
    j=text.index(stop,i)
    path.write_text(text[:i]+body+'\n'+text[j:])


def install(folder, stage):
    src=folder/'loop/src/hourly'
    abi=(stage/'abi/replay.rs').read_text()
    # The fault build traps on entry to the chosen generated binding.
    # A green original test under this setting would leave that entry unproved.
    names=re.findall(r'pub fn lo_replay_(\w+)\(',abi)
    for name in names:
        i=abi.index('{',abi.index('pub fn lo_replay_'+name+'('))+1
        abi=abi[:i]+f'''
    if let Some(p)=std::env::var_os("REPLAY_WITNESS") {{
        use std::io::Write;
        thread_local!{{ static SEEN:std::cell::Cell<bool>=const {{std::cell::Cell::new(false)}}; }}
        if !SEEN.with(|c|c.replace(true)) {{
            let call=format!("{{}} {name}\\n",std::thread::current().name().unwrap_or("-"));
            std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap()
                .write_all(call.as_bytes()).unwrap();
        }}
    }}
    if std::env::var("REPLAY_DISABLE").as_deref()==Ok("{name}") {{
        panic!("disabled replay binding {name}");
    }}
'''+abi[i:]
    (src/'abi.rs').write_text(abi)
    with src.with_suffix('.rs').open('a') as f:
        f.write('\nmod abi;\n')
    build=folder/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {',f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={stage}");
    println!("cargo:rustc-link-lib=static=replay");'''))
    replace(src/'replay.rs','pub(super) fn simulate(', 'pub(super) struct Projection',
            Path('oracle/packet.rs').read_text()+Path('oracle/adapter/simulate.rs').read_text())
    replace(src/'timings.rs','    fn resolve<T>(', '    pub(crate) fn read(',
            Path('oracle/adapter/resolve.rs').read_text())
    from expand import apply
    apply(src,replace)
    with src.with_suffix('.rs').open('a') as f:
        f.write('\n'+Path('oracle/contract.rs').read_text())
    return names
