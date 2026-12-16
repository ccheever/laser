"""Make each public payload adapter prove that the K answer reaches its caller."""
import hashlib
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

CASES = {
    'verify_android_so': 'b"", "lib.so"',
    'verify_ios_binary': 'b"", "device", false',
    'verify_ios_unsigned_binary': 'b"", "host", false',
    'verify_host_executable': 'b"", "x86_64-unknown-linux-gnu", "host"',
    'verify_directory': 'Component::Core, Path::new("missing"), "aarch64-apple-darwin", true',
}


def check(work, target):
    adapter = (work/'bridge.rs').read_text()
    entries = re.findall(r'^pub fn (\w+)\(', adapter, re.M)
    assert entries and set(entries) == CASES.keys() and len(entries) == len(CASES)
    bindings = (work/'xtc.rs').read_text()
    # Preserve the real ABI call, including its contract checks. A refusal
    # becomes a successful K reply only in the temporary comparison build.
    for name in ('xtc_payload', 'xtc_payload_step'):
        start = bindings.index('pub fn '+name+'(')
        end = bindings.index('    Ok(out_ret)', start)
        assert 'laser_'+name+'(' in bindings[start:end]
        change = '    if crate::perturbed() { '
        if name == 'xtc_payload_step':
            change += 'job[0]=0; job[10]=0; '
        change += 'return Ok(0); }\n'
        bindings = bindings[:end]+change+bindings[end:]
    main = '''#![allow(unused_imports, dead_code)]
mod xtc;
mod bridge;
use exact_toolchain::{payload, Result, Refusal, Component};
use std::path::Path;
fn perturbed() -> bool { std::env::args().nth(1).is_some() }
fn main() {
'''
    for name in entries:
        call = name+'('+CASES[name]+')'
        main += f'''
    let stock = payload::{call}.unwrap_err();
    let actual = bridge::{call};
    let answer = if option_env!("XTC_OVERRIDE") == Some("{name}") {{
        payload::{call}
    }} else {{ actual }};
    if perturbed() {{
        if answer.is_err() {{ eprintln!("discarded {name}"); std::process::exit(42); }}
    }} else {{
        let e = answer.unwrap_err();
        assert_eq!((stock.code,stock.reason,stock.remedy),(e.code,e.reason,e.remedy));
    }}
    println!("{name}");
'''
    main += '}\n'
    command = ['cargo','rustc','--offline','--locked','--release','--bin','xtc-impact',
               '--','-L',str(work),'-l','static=xtc']
    refused = []
    with tempfile.TemporaryDirectory(dir=work/'tmp') as tmp:
        folder = Path(tmp)
        for name in ('Cargo.lock','bridge.rs'):
            shutil.copyfile(work/name, folder/name)
        (folder/'Cargo.toml').write_text((work/'Cargo.toml').read_text().replace(
            'name = "xtc-oracle"\npath = "main.rs"', 'name = "xtc-impact"\npath = "main.rs"'))
        (folder/'main.rs').write_text(main)
        (folder/'xtc.rs').write_text(bindings)
        exe = target/'release/xtc-impact'
        for entry in ['',*entries]:
            build = subprocess.run(command, cwd=folder, env=dict(os.environ,XTC_OVERRIDE=entry),
                                   text=True,capture_output=True)
            if build.returncode:
                raise RuntimeError(build.stderr[-1400:])
            stock = subprocess.run([exe],cwd=folder,check=True,text=True,capture_output=True)
            assert stock.stdout.splitlines()==entries
            trial = subprocess.run([exe,'perturb'],cwd=folder,text=True,capture_output=True)
            if entry:
                assert trial.returncode==42 and trial.stderr.strip()=='discarded '+entry, (entry,trial)
                refused.append(entry)
            else:
                assert trial.returncode==0 and trial.stdout.splitlines()==entries, trial
    assert refused==entries
    return dict(entries=entries,refused=refused,build=' '.join(command).replace(str(work),'$WORK'),
                adapter_sha256=hashlib.sha256(adapter.encode()).hexdigest(),
                driver_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest())


if __name__=='__main__':
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    print(check(target/'xtc/payload',target))
