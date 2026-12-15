"""Run independent, named implementation mutations in a single test build.
Copy the affected function and any path back to a test. Original tests are
kept intact so a failed control or unrelated compile error cannot count.
"""
from pathlib import Path
import re
import sys
import subprocess

text=Path('replay.lsrk').read_text()
seeds=[
    ('head','v<3 or v>5','v<4 or v>5',50),
    ('storage','storage==0 or storage==2','storage==0 or storage==3',0),
    ('order','not scan and previous>id','not scan and previous<id',0),
    ('content','storage==1 and n!=0','storage==1 and n==0',0),
    ('pending','if status!=0: return gc_saves_bad(p:, code: 10','if status==0: return gc_saves_bad(p:, code: 10',0),
    ('route','if invalid or paths.len%2!=0','if not invalid or paths.len%2!=0',0),
    ('refusal','held save identity ','bad save identity ',0),
    ('outcome','if counters[i]!=0','if counters[i]==0',0),
    ('writer','src: b"EXACT3GS"','src: b"EXACT3GT"',0),
    ('hash','word: emitted, rounds: 1','word: 0, rounds: 1',0),
    ('plan','if kind==2 and content: continue','if kind==1 and content: continue',0),
    ('classes','if slot==m: return GcSavesAdmission','if slot!=m: return GcSavesAdmission',0),
    ('legacy','if current.status!=0: return current.status','if true: return current.status',0),
]
# Select one or more tests known to exercise each decision.
cases=dict(head=['head_50'],storage=['case_0'],order=['case_0','case_19','case_20'],
           content=['case_30','case_31','case_32'],pending=['case_0'],route=['route_0'],
           refusal=['refusal_102'],outcome=['outcome_counters'],writer=['write_0'],
           hash=['digest_0'],plan=['plan_steps'],classes=['resource_classes'],legacy=['legacy_input'])
blocks={m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*',text,re.M)}
program=[text]
for key,before,after,_ in seeds:
    fn,=[name for name,src in blocks.items() if before in src and not name.startswith('test_')]
    renamed={fn:'gc_saves_bad_'+key+'_'+fn}
    def copy(name):
        src=blocks[name]
        for called in re.findall(r'\b(\w+)\(',src.split('\n',1)[1]):
            if called in blocks and called not in renamed:
                copy(called)
        if name!=fn and not any(re.search(r'\b'+n+r'\(',src) for n in renamed): return
        renamed[name]=('test_gc_saves_bad_' if name.startswith('test_') else 'gc_saves_bad_')+key+'_'+name
        if name==fn: src=src.replace(before,after)
        program.append(re.sub(r'\b\w+\b',lambda m:renamed.get(m[0],m[0]),src))
    copy(fn)
    for name in cases[key]:
        copy('test_gc_saves_'+name)
Path('mutant.lsrk').write_text('\n'.join(program))
proc=subprocess.run([sys.argv[1],'test','mutant.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
Path('mutant.log').write_text(proc.stdout)
assert proc.returncode!=0
fails=re.findall(r'FAIL (test_\w+):',proc.stdout)
assert all(f.startswith('test_gc_saves_bad_') for f in fails)
for key,_,_,_ in seeds:
    assert any(f.startswith('test_gc_saves_bad_'+key+'_') for f in fails), (key, proc.stdout[-512:])
print(len(seeds))
