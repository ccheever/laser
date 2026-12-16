"""Derive literals from the pin. Keep constructor and private tests intact."""
import re
def clock_cases(src):
    tests=[src/'src/hosted_tests.rs', *sorted((src/'tests').rglob('*.rs'))]
    inputs=[]
    for path in tests:
        for call in re.finditer(r'(?:\.event_time|\.pointer|exact_world_key_usage|exact_world_gamepad_\w+|exact_world_pointer)\(([^()]*)\)',path.read_text()):
            value=call[1].strip().rstrip(',').split(',')[-1].strip()
            if re.fullmatch(r'-?\d+\.\d+',value): inputs.append(value)
    assert '1.5' in inputs and '-1.0' in inputs
    return ', '.join(inputs)

def private_cases(dst,run):
    from pathlib import Path as P
    src=dst/'apple/world/src'
    with (src/'lib.rs').open('a') as f:
        f.write(r'''
#[cfg(test)]
fn aw_bytes(data:&[u8])->String {
    let mut s=String::from("b\"");
    for byte in data {s.push_str(&format!("\\x{byte:02x}"));}
    s.push('"');
    s
}
''')
    for probe in sorted(P('oracle').glob('probe_*.rs')):
        with (src/(probe.name[6:])).open('a') as f:
            f.write('\n'+probe.read_text())
    data=run('cargo','test','--offline','--locked','-p','exact-apple-world','--lib','aw_capture','--','--nocapture','--test-threads=1',cwd=dst/'game')
    rows=re.findall(r'AW ([^\n]+)',data)
    assert rows
    return '\n'.join(rows)+'\n'

def generated(dst,work,run):
    from native import link
    from pathlib import Path as P
    src=dst/'apple/world/src'
    link(src.parent,work,src/'k.rs')
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod k;\n')
    with (src/'store.rs').open('a') as f:
        f.write('\n#[cfg(test)] pub(crate) fn aw_capture_stem(s:&str)->String {stem(s)}\n')
    with (src/'ffi.rs').open('a') as f: f.write('\n'+P('oracle/ffi_cases.rs').read_text())
    host=src/'hosted.rs'
    original=host.read_text()
    assert original.count('mod fixture {')==1
    host.write_text(original.replace('mod fixture {','mod fixture {\n'+P('oracle/fixture_reference.rs').read_text()))
    copy=P('oracle/adapter/controls.inc').read_text().split('fn aw_stash_bytes',1)[1].split('impl WorldSession',1)[0]
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)]\nfn aw_stash_bytes'+copy)
    with (src/'hosted_tests.rs').open('a') as f:
        f.write('\n'+P('oracle/adapter/keys.inc').read_text())
        f.write('\n'+P('oracle/key_cases.rs').read_text())
        f.write('\n'+P('oracle/numeric.rs').read_text())
        f.write('\n'+P('oracle/fuzz.rs').read_text())
    log=run('cargo','test','--offline','--locked','-p','exact-apple-world','--lib','aw_capture_generated','--','--nocapture',cwd=dst/'game')
    m=re.search(r'GENERATED (\d+) \[([\d, ]+)\]',log)
    assert m and int(m[1])>=1000000
    scalars=int(re.search(r'SCALARS (\d+)',log)[1])
    assert scalars==1112064
    numeric=int(re.search(r'NUMERIC (\d+)',log)[1])
    assert numeric>=4096
    actions=int(re.search(r'ACTIONS (\d+)',log)[1])
    assert actions==4096
    return dict(actions=actions,numeric=numeric,iterations=int(m[1]),unicode_scalars=scalars,
        entries="stash history wake write read head tail metadata valid origin stem event utf8_part post object open cut prefix mount_match keep_key equal fixture_message stem_chunk".split(),envelope_outcomes=[int(i) for i in m[2].split(',')])
