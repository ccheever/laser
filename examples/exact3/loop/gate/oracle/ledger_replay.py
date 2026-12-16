"""The fast mutation stage needs only the fixed Rust answers and K."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys


def tests():
    for i,raw in enumerate(Path('oracle/ledger-vectors.txt').read_text().splitlines()):
        tag,*inputs,expected=json.loads(raw)
        lines=[]

        def words(name,values,kind='u64'):
            lines.append(f'var {name}: FixedArray[{kind},{max(1,len(values))}]=fixed_new()')
            lines.extend(f'{name}[{j}]={n}' for j,n in enumerate(values) if n)
            return f'{name}.as_slice().take({len(values)})'

        if tag==0:
            cost,elapsed,cpu,bits,flags=inputs
            words('dst',cost)
            args=', '.join(f'{key}: {str(bool(flags&(1<<j))).lower()}' for j,key in
                           enumerate(['building','last','success','timed','late']))
            lines.append(f'if lo_gate_debit(edit cost: dst.as_mut_slice(), elapsed: {elapsed}, cpu: {cpu}, budget_bits: {bits}, {args}, checked: false)!=5: return false')
        else:
            data,*spans=inputs
            text='b"'+''.join(f'\\x{b:02x}' for b in data)+'"'
            if tag==1:
                have=words('have',spans[0])
                want=words('want',spans[1])
                call=f'lo_gate_unreported(text: {text}, reported: {have}, selected: {want}'
                n=len(spans[1])
            else:
                assert tag==2
                files=words('files',spans[0])
                call=f'lo_gate_remove(text: {text}, files: {files}'
                n=len(expected)
            words('dst',[0]*n,'u32')
            lines.append(f'if {call}, edit dst: dst.as_mut_slice())!={len(expected)}: return false')
        lines.extend(f'if dst[{j}]!={n}: return false' for j,n in enumerate(expected))
        lines.append('return true')
        yield f'pub fn test_lo_gate_ledger_{i}() -> bool:\n\t'+'\n\t'.join(lines)+'\n'
    yield Path('oracle/ledger-guards.lsrk').read_text()


def join(files):
    lines='\n'.join(Path(f).read_text() for f in files).splitlines()
    return '\n'.join(sorted(lines,key=lambda s:not s.startswith('from "')))+'\n'


if __name__=='__main__':
    shutil.copy('vendor/base/text.lsrk','text.lsrk')
    cases=list(tests())
    if sys.argv[1]=='fast':
        cases=cases[:-1]
    program=join(['command.lsrk','policy.lsrk','diagnostic.lsrk','pending.lsrk','ledger.lsrk'])+'\n'.join(cases)
    Path('probe.lsrk').write_text(program)
    proc=subprocess.run([os.environ['LASER'],'test','probe.lsrk','--json'],text=True,stdout=subprocess.PIPE)
    if proc.returncode:
        print(proc.stdout[:1200])
        sys.exit(1)
    r=json.loads(proc.stdout)
    assert r['ok'] and r['entry_errors']==0 and r['failed']==0 and len(r['arms'])==3
    entry,=r['entries']
    assert entry['status']=='complete' and len(entry['tests'])==r['passed']==program.count('pub fn test_')
    print(r['passed'])
