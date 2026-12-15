"""Measure sibling-import support without changing the frozen declarations."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

src = Path(__file__).resolve().parents[1]
types = (src/'types.lsrk').read_text()
work = Path(tempfile.mkdtemp(dir=os.environ['TMPDIR'],prefix='record-imports.'))
print(work,flush=True)
rows = dict(re.findall(r'(?m)^record (\w+):\n((?:\t[^\n]+\n)+)',types))
assert len(rows) == 131
result = {'supported':[], 'rejected':{}, 'probes':{}}

def trial(fields, consumer, cmd='check', extra=()):
    (work/'fields.lsrk').write_text(fields)
    (work/'consumer.lsrk').write_text(consumer)
    built = subprocess.run([os.environ['LASER'],cmd,'consumer.lsrk',*extra],cwd=work,
                           stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    return built.returncode,built.stdout.replace(str(work)+'/', '')

# Field types a public record may hold since compiler update 6: fixed-
# width numbers, floats, bool and other public records.
SCALARS = {'u8':'1','u32':'1','u64':'1','i32':'1','i64':'1','bool':'true','f32':'1.0','f64':'1.0'}

def fields_of(name):
    return [tuple(part.strip() for part in line.split(':',1)) for line in rows[name].splitlines()]

def nested(name, seen=None):
    """name and every record its fields hold, innermost first."""
    seen = [] if seen is None else seen
    for _, ty in fields_of(name):
        if ty in rows and ty not in seen:
            nested(ty, seen)
    if name not in seen:
        seen.append(name)
    return seen

def value(ty):
    if ty in SCALARS:
        return SCALARS[ty]
    if ty in rows:
        return ty+'('+', '.join(f'{key}: {value(t)}' for key, t in fields_of(ty))+')'
    return '0'

def user(name, fields, idx):
    """Build one value of every field's type and read one field back."""
    key, ty = next(((k, t) for k, t in fields_of(name) if t in SCALARS), fields_of(name)[-1])
    read = f'x.{key}' if ty=='bool' else f'x.{key}=={SCALARS[ty]}' if ty in SCALARS else 'true'
    return (f'pub fn plan_record_{idx}() -> bool:\n\tfacets no_gc\n'
            f'\tlet x={value(name)}\n\treturn {read}\n')

for i,(name, fields) in enumerate(rows.items()):
    family=nested(name)
    provider=''.join(f'pub record {n}:\n{rows[n]}' for n in family)
    consumer=f'from "fields.lsrk" import {", ".join(family)}\n'+user(name,fields,i)
    status,log=trial(provider,consumer)
    if status:
        if 'require a fixed-width integer' not in log:
            raise RuntimeError(name+': '+log[:800])
        result['rejected'][name]=[line.strip() for line in fields.splitlines()
                                  if line.split(': ')[1] not in SCALARS and line.split(': ')[1] not in rows]
    else:
        result['supported'].append(name)

names=result['supported']
provider=''.join(f'pub record {name}:\n{rows[name]}\n' for name in names)
consumer='from "fields.lsrk" import '+', '.join(names)+'\n'
consumer+=''.join(user(name,rows[name],i) for i,name in enumerate(names))
for cmd,extra in [('check',()),('build',('--release','--lean','--static-lib','librecords.a'))]:
    status,log=trial(provider,consumer,cmd,extra)
    print(cmd,status,log[:230])
    result[cmd] = status
(work/'qualified.lsrk').write_text(provider)
(work/'all.lsrk').write_text(consumer)

field='pub record PlanPage:\n\tbits: u32\n'
load='from "fields.lsrk" import PlanPage\n'
use='pub fn plan_probe() -> u32:\n\tlet x=PlanPage(bits: 0)\n\treturn x.bits\n'
for key,defs,body,extra in [
    ('private',field[4:],load+use,()),
    ('bool',field.replace('u32','bool'),load+use.replace('-> u32','-> bool').replace('bits: 0','bits: false'),()),
    ('nested',field+'pub record PlanOuter:\n\tpage: PlanPage\n',load+use,()),
    ('sum','pub sum PlanStatus:\n\tOk\n\tFull\n','from "fields.lsrk" import PlanStatus\npub fn plan_test() -> bool:\n\treturn PlanStatus.Ok==PlanStatus.Full\n',()),
    ('function',field+'fn plan_helper() -> u32:\n\treturn 0\n',load+use,()),
    ('wasm',field,load+use,('--target=wasm32',)),
    ('parameter',field+'pub fn plan_read(x: PlanPage) -> u32:\n\treturn x.bits\n',
     'from "fields.lsrk" import PlanPage, plan_read\n'+use.replace('return x.bits','return plan_read(x)'),()),
    ('return',field+'pub fn plan_make() -> PlanPage:\n\treturn PlanPage(bits: 0)\n',
     'from "fields.lsrk" import PlanPage, plan_make\n'+use.replace('PlanPage(bits: 0)','plan_make()'),()),
]:
    status,log=trial(defs,body,extra=extra)
    print(key,status,log[:150])
    result['probes'][key]=dict(provider=defs,consumer=body,args=list(extra),exit=status,diagnostic=re.sub(r'\d+\.\d+ ms','<time>',log.strip())[:500])
result['page'] = None
if (src/'values/page.lsrk').exists():
    constants=''.join(re.findall(r'(?m)^const PLAN_(?:NONE|INLINE_CAP):[^\n]*\n',types))
    actual=load.rstrip()+', PlanValue\n'+constants+(src/'values/scalar.lsrk').read_text()+'\n'+(src/'values/page.lsrk').read_text()+'\n'+(src/'values/fields.lsrk').read_text()
    status,log=trial(provider,actual,'build',('--release','--lean','--static-lib','libpage.a'))
    result['page']=status
    print('page',status,log[:160])
print('accepted',len(names),'refused',len(result['rejected']))
(work/'report.json').write_text(json.dumps(result,indent=2)+'\n')
assert result['check']==result['build']==0 and result['page'] in (None,0)
if len(os.sys.argv)>1:
    source=Path(os.sys.argv[1])
    s=source.read_text()
    for name in names:
        block='record '+name+':\n'+rows[name]
        assert s.count(block)==1
        s=s.replace(block,'')
    used=[n for n in names if re.search(r'\b'+n+r'\b',s)]
    source.with_name('fields.lsrk').write_text(provider)
    # Pass and return an imported record across a real module boundary.
    # Only visibility changes in the generated sibling. Keep the public
    # scalar entry in the consuming module, including its ABI annotation.
    page=(src/'values/page.lsrk').read_text()
    page_import=''
    result['page_functions']=[]
    # A group's own join (texts) may not reach the page entry. Only a
    # source that holds it splits it into a sibling module.
    assert s.count(page) in (0,1)
    if s.count(page)==1:
        functions,entry=page.split('@export_abi')
        sibling=load+functions.replace('\nfn ','\npub fn ')
        source.with_name('page_bits.lsrk').write_text(sibling)
        page_import='from "page_bits.lsrk" import plan_page_from_bits, plan_page_in_background\n'
        s=s.replace(page,'@export_abi'+entry)
        source.with_name('page_user.lsrk').write_text(load+page_import+'@export_abi'+entry)
        result['page_functions']=re.findall(r'(?m)^pub fn (\w+)',sibling)
    source.with_name('imported.lsrk').write_text('from "fields.lsrk" import '+', '.join(used)+'\n'+page_import+s)
    result['used']=used
    source.with_name('imports.json').write_text(json.dumps(result,indent=2)+'\n')
