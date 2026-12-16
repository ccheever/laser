"""Inject in scratch only. A compilation failure is never a killed mutation."""
from pathlib import Path
import subprocess,os
s=Path(os.environ['S'])
cases=[
('0xcbf29ce484222325','0xcbf29ce484222324','wire'),
('if mode!=1: w[3]=end','if mode<=2: w[3]=end','wire'),
('magic=0x50524745','magic=0x50524744','replies'),
('gd_cases[p+1]==0','gd_cases[p+1]!=0','replies'),
('return 8\n','return 7\n','compressed'),
('life.bits=bits^flag','life.bits=bits^flag\n\t\tif event==7: life.bits=life.bits&0xfffffffb','overlapping'),
('life.generation+1','life.generation+0','overlapping'),
('wake.feedback=true','wake.feedback=false','wake'),
('wake.epoch+%1','wake.epoch+%0','wake'),
('if body==7: return 1','if body==7: return 3','outcomes'),
('if body==8: return presentation','if body==8: return 1','outcomes'),
('if body==7: return 1','if body==0: return 2\n\tif body==7: return 1','outcomes'),
]
for i,(before,after,test) in enumerate(cases):
    src=''.join(Path(x+'.lsrk').read_text() for x in 'vendor/base/007/checksum vendor/base/007/radix schema types lifecycle pacing shader wire tests/test_wire tests/compressed tests/test_lifecycle tests/test_pacing'.split())
    assert before in src,before
    mut=s/'mut.lsrk'
    mut.write_text(src.replace(before,after,1))
    result=subprocess.run([os.environ['LASER'],'test',mut],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (s/f'mut{i}.log').write_text(result.stdout)
    assert result.returncode and 'FAIL test_gd_'+test in result.stdout, result.stdout[:1000]
    print('killed',i,test,flush=True)

# Compile one edit per library. Only an observed answer difference from
# the unmodified corpus counts. Compiler failures and traps fail this run.
first=len(cases)
cases=[
    ('return 42\n','return 41\n','buffer bounds'),
    ('return 61\n','return 60\n','texture layer'),
    ('return 64\n','return 63\n','block alignment'),
    ('return 12\n','return 11\n','layout uniqueness'),
    ('if alias: return 111','if alias: return 0','compute alias'),
    ('return 101\n','return 100\n','compute overlap'),
    ('n: kept, kept: true','n: kept, kept: false','retained charges'),
    ('if render!=(w[23]!=0): return 8','if render!=(w[23]!=0): return 9','command order'),
    ('if gd_entry(w: w, kind: kind, key: w[h])!=0: return 41','if gd_entry(w: w, kind: kind, key: w[h])!=0: return 40','duplicate key'),
    ('n>16: return 4','n>15: return 4','sampler'),
    ('if w[target]==0 and w[47]==0: outcome=1','if w[target]==0 and w[47]==0: outcome=2','hidden outcome'),
    ('w[49]=w[49]+count','w[49]=w[49]+0','poll'),
    ('w[48]=w[48]+1','w[48]=w[48]+0','record history'),
    ('Generated from Rust','generated from Rust','frame schema'),
    ('Generated from the Rust','generated from the Rust','reply schema'),
    ('0123456789abcdef','0123456789abcdeg','frame corpus'),
]
directory=s/'mutants'
directory.mkdir(exist_ok=True)
for before,after,label in cases:
    src=(s/'device.lsrk').read_text()
    assert before in src,before
    mut=directory/'device.lsrk'
    if label=='layout uniqueness':
        start=src.index('fn gd_group_layout') if 'fn gd_group_layout' in src else src.index(Path('bindings.lsrk').read_text())
        src=src[:start]+src[start:].replace(before,after,1)
    else:
        src=src.replace(before,after,1)
    mut.write_text(src)
    subprocess.run([os.environ['LASER'],'build',mut,'--lean','--dev','--force-all-checks','--emit-abi',directory],check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['clang','-std=c11','-ffp-contract=off','-I',directory,'oracle/check.c',directory/'device.c','-lm','-o',directory/'run'],check=True)
    diff=subprocess.run([directory/'run'],cwd=s,stdout=subprocess.PIPE,text=True)
    assert diff.returncode==3 and 'mismatch' in diff.stdout,(label,diff.returncode,diff.stdout)
    print('killed',label,diff.stdout.strip(),flush=True)

# Independent audit probes. Include all direct private-state checks. A
# checked overflow in M7 must be observed by test_gd_wrap as a failed test.
from trial import source, run
import tempfile
audits=[
    ("validate","w[d+1]>127","w[d+1]>128"),
    ("validate","size==0 or off%4!=0 or size%4!=0","off%4!=0 or size%4!=0"),
    ("validate","(lo&0x7fffffff)>(hi","(lo&0x7fffffff)>=(hi"),
    ("commands",")<completion",")>completion"),
    ("commands","levels>32","levels>31"),
    ("validate","for i in 0..<4:","for i in 0..<3:"),
    ("pacing","epoch+%1","epoch+1"),
    ("commands","x<=limit and n<=limit-x","x+%n<=limit"),
    ("table","if not attach: w[link]=w[p+1]","if not attach: w[link]=p"),
    ("table","w[5]=generation\n\tw[0]=gd_start","w[5]=w[5]\n\tw[0]=gd_start"),
    ("validate","w[r+2]==0 or w[r+3]==0","w[r+2]==0 and w[r+3]==0"),
    ("commands","u>63","u>64"),
    ("compute","w[c+1+i]>65535","w[c+1+i]>65536")
]
for i,(file,before,after) in enumerate(audits,1):
    original=Path(file+'.lsrk').read_text()
    assert original.count(before)==1,(file,before)
    mutant=source().replace(original.encode(),original.replace(before,after).encode(),1)
    assert mutant!=source()
    with tempfile.TemporaryDirectory(dir=s) as tmp:
        result=run(mutant,Path(tmp))
    assert result==3,(i,result)
    print('killed',f'M{i}',file,before,'->',after,flush=True)
print('attempted',first+len(cases)+len(audits),flush=True)
