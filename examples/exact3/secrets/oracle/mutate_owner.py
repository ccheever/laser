"""Replay the committed memory operations through the native K owner."""
from pathlib import Path
import os
import re
import subprocess
import tempfile

calls = []
for line in Path('oracle/memory_vectors.lsrk').read_text().splitlines():
    if 'sec_write(' in line:
        key, value, present, exclusive, status = re.search(
            r'name: (.+),value: (.+),present: (\w+),exclusive: (\w+)\)!=(\d+)', line).groups()
        calls.append(f'assert_eq!(s.write(0,{key},{value},{present},{exclusive}).unwrap(),{status});')
    elif 'sec_read(' in line:
        key, size = re.search(r'name: (.+),edit dst:.*\)!=(\d+)', line).groups()
        calls.append(f'assert_eq!(s.read(0,{key},&mut dst,&mut trace).unwrap(),{size});')
    elif 'gr_eq(' in line:
        length, expected = re.search(r'take\((\d+)\),b: (.+)\): return', line).groups()
        calls.append(f'assert_eq!(&dst[..{length}],{expected});')
assert calls
with tempfile.TemporaryDirectory() as temp:
    work = Path(temp)
    src = work/'records.lsrk'
    src.write_text('\n'.join(Path(p+'.lsrk').read_text() for p in ['types','memory','owner']))
    subprocess.run([os.environ['LASER'],'build',src,'--owner','SecRecords','--lean','--release',
                    '--emit-abi',work,'--static-lib',work/'librecords.a'],check=True)
    (work/'test.rs').write_text('''
include!("records.rs");
fn main() {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut trace = [0_u32;32];
    let mut dst = [0_u8;64];
'''+'\n'.join(calls)+'\n}\n')
    subprocess.run(['rustc','--edition=2021','test.rs','-Lnative=.','-lstatic=records',
                    '-o','replay'],cwd=work,check=True)
    subprocess.run([work/'replay'],check=True)
