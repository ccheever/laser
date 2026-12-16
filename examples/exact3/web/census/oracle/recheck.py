"""Retry the previously unobserved changes against the extended boundaries."""
from pathlib import Path
import json
import os
import subprocess

from mutate import closure
from replay import tests

changes = [
    ('|virtualized|','|virtualizeb|'),
    ('|tooltip-shortcut|','|tooltip-shortcuu|'),
    ('dead.len!=count','dead.len<count'),
    ('regions.len%5','regions.len%6'),
    ('root.len!=0 and root[','root['),
    ('if message.len>=2:', 'if true:'),
    ('if message.len>=2:', 'if message.len>2:'),
    ('if base_validate(id)!=as_u64(id.len) or base_validate(message)!=as_u64(message.len):','if false:'),
    ('or base_validate(detail)','and base_validate(detail)'),
    ('if a>store.len or n>store.len-a:', 'if false:'),
    ('if store.len-pos<17:', 'if false:'),
    ('end<start or end>store.len','end<=start or end>store.len'),
    ('return rows.push(row)', 'return true'),
    ('if first<second:', 'if false:'),
    ('if pc<next:', 'if false:'),
    ('if right<end and web_census_order(data:,a: rows.at(right),b: item,mode:)<0:', 'if right<end and web_census_order(data:,a: rows.at(right),b: item,mode:)<=0:'),
    ('end<start or end>ids.len', 'false'),
    ('if found<0 and as_u64', 'if found<=0 and as_u64'),
    ('if first>second:', 'if false:'),
    ('\treturn false\n\nfn web_census_under','\treturn true\n\nfn web_census_under'),
    ('literal arms",start: 0)>=0','literal arms",start: 0)>0'),
    ('or base_validate(need)','and base_validate(need)'),
    ('or base_validate(error)','and base_validate(error)'),
    ('pos<0: return pos\n\tlet at','false: return pos\n\tlet at'),
    ('(script and web','(script or web'),
    ('(markup and web','(markup or web'),
    ('data.len-pos<9','data.len+pos<9'),
    ('data.len-pos<9','data.len-pos<8'),
    ('if at==rows.len: return -1','if false: return -1'),
    ('if at==rows.len: return -1','if at==rows.len: return -0'),
    ('if at==rows.len: return -1','if at==rows.len: return -2'),
    ('row.size>=8','row.size>8'),
    ('row.size>=8','row.size>=9'),
    ('row.size>=8','row.size>=7'),
    ('(bits&3)==3','(bits&3)!=3'),
    ('(bits&4)==0','(bits&4)!=0'),
]
work=Path(os.environ["TMPDIR"])
src=work/'repeat.lsrk'
wasm=work/'repeat.wasm'
program='\n'.join(Path(f).read_text() for f in Path('order').read_text().split())
tail=tests()
observed=[]
for good,bad in [('', '')]+changes:
    if good:
        target = 'census.lsrk' if good == 'data.len-pos<9' else None
        if target:
            body = Path(target).read_text()
            assert body.count(good)==1
            changed = program.replace(body,body.replace(good,bad))
        else:
            assert program.count(good)==1,good
            changed = program.replace(good,bad)
    else:
        changed = program
    src.write_text(closure(changed)+'\n'+tail)
    subprocess.run([os.environ['LASER'],'build',src,'--dev','--lean','--target=wasm32','-o',wasm],
                   check=True,stdout=subprocess.DEVNULL)
    result=subprocess.run(['node','oracle/wasm.mjs',wasm,str(tail.count('pub fn test_web_'))],
                          capture_output=True,text=True)
    if good:
        assert result.returncode and 'test_web_' in result.stderr and 'AssertionError' in result.stderr, (good,bad,result.stderr)
        observed.append([good,bad])
    else:
        assert not result.returncode, result.stderr
    print(good,bad,flush=True)
(work/'rechecks.json').write_text(json.dumps(observed,indent=2)+'\n')
