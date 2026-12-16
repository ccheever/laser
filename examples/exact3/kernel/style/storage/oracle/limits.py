"""Install checked size conversions in the group's disposable adapter."""
from pathlib import Path


def checked_result(text):
    # The upper word identifies an error string or a scratch request.
    return (text.replace('scratch.resize((n as u32) as usize, 0)',
                         'scratch.resize(u32::try_from(n - (1i64 << 33)).unwrap() as usize, 0)')
                .replace('dst[..(n as u32) as usize]',
                         'dst[..u32::try_from(n - (1i64 << 32)).unwrap() as usize]'))


def raw_adapter(dest):
    text=Path('oracle/adapter/raw.rs').read_text()
    text=text[text.index('fn raw_generate('):]
    start=text.index('    let size = u32::try_from(source.len())')
    end=text.index('    let mut image',start)
    checked="""    let capacities = storage_space(source.len())?;
    let cap = |i: usize| capacities[i];
"""
    prefix=Path('storage/oracle/space.inc').read_text()
    dest.write_text(prefix+checked_result(text[:start]+checked+text[end:]))
