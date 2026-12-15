"""Preserve lib.rs, all #[cfg(test)] blocks and the entire dependent."""
from pathlib import Path
import shutil

def prepare(path):
    src=path/'intl/src'
    adapter=Path('oracle/adapter')
    abi=path/'abi'
    abi.mkdir(exist_ok=True)
    (abi/'Cargo.toml').write_text("""[package]
name="intl-abi"
version="0.1.0"
edition="2021"
[lib]
path="abi.rs"
""")
    for f in ['abi.rs','build.rs']:
        shutil.copy(adapter/f,abi)
    manifest=path/'intl/Cargo.toml'
    lines=[l for l in manifest.read_text().splitlines() if ' = {' not in l or l.startswith('icu_provider ')]
    lines=[l for l in lines if not l.startswith(('chrono-tz ', 'writeable '))]
    manifest.write_text('\n'.join(lines)+'\nintl-abi = { path = "../abi" }\n')
    shutil.copy(adapter/'blob.rs',src)
    mod=src/'catalogue.rs'
    ref=mod.read_text()
    tests=ref[ref.index('#[cfg(test)]'):]
    types=ref[ref.index('#[derive',ref.index('self.map.insert(key, val);\n    }')):ref.index('struct DateKey')]
    types=types[:types.rindex('#[derive')]
    types=types.replace('Debug, PartialEq, Eq, Hash)]\npub struct NumberOptions',
                        'Debug, Eq, Hash)]\npub struct NumberOptions')
    types=types.replace('Copy, Debug, Default, PartialEq, Eq, Hash)]\npub enum NumberNotation',
                        'Copy, Debug, PartialEq, Eq, Hash)]\npub enum NumberNotation')
    types=types.replace('    #[default]\n    Standard,','    Standard,')
    for name in ['NumberOptions','DateTimeOptions']:
        start=types.index('impl Default for '+name)
        types=types[:start]+types[types.index('#[derive',start):]
    cap=Path('cache.lsrk').read_text().split('const INTL_CAP: u32=')[1].splitlines()[0]
    mod.write_text(f'pub const MAX_FORMATTER_CACHE_ENTRIES:usize={cap};\n'+types+
                   (adapter/'catalogue.rs').read_text()+'\n'+tests)
    assert mod.read_text().endswith(tests)
