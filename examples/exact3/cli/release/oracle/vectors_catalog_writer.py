import json
from pathlib import Path
import shutil
from replay import lit
from sweep import fragment
from vectors_verify import field


def prefix(w, common):
    for f in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(f,w)
    hdr = 'from "json.lsrk" import base_quote\nfrom "number.lsrk" import base_digits\n'
    return (hdr + common + fragment('catalog/version.lsrk','xcli_c_quoted') +
            fragment('catalog/operations.lsrk','xcli_ct_bool') +
            fragment('release/success.lsrk','xcli_update_number'))


def inputs(c):
    yield 0,len(c['releases']),c['has_more_pages'],False, [c[k] for k in
        ('domain','channel','target','head_targets_sha256')], [c[k] for k in
        ('root_version','head_sequence','issued_at','expires_at','pages_fetched')]
    for row in c['releases']:
        yield 1,len(row['parts']),row['status']=='withdrawn','version' in row, [row.get(k,'') for k in
            ('commit','version','record_sha256','core_sha256')], [row[k] for k in
            ('sequence','signed_at','core_bytes')] + [0,0]
        for name,part in row['parts'].items():
            yield 2,0,False,False,[name,part['sha256'],'',''],[part['archive_bytes'],0,0,0,0]
    yield 3,0,False,False,['']*4,[0]*5


def replay(oracle):
    tests = [(oracle/'catalog_private.lsrk').read_text()]
    for i,(doc,text) in enumerate(map(json.loads,(oracle/'catalog.jsonl').read_text().splitlines())):
        expected = field(doc)+field(text)
        lines = [f'pub fn test_xcli_catalog_{i}() -> bool:', '\tfacets fuel',
                 '\tvar s: FixedArray[u32,7]=fixed_new()', '\tvar v: FixedArray[u64,5]=fixed_new()',
                 '\tvar d: FixedArray[u8,2048]=fixed_new()', '\tvar t: FixedArray[u8,512]=fixed_new()',
                 '\tvar r=XcliProviderSuccess(step: 0,result: 0,text: 0,head_age_warning: 99)']
        for op,n,flag,present,fields,values in inputs(json.loads(doc)):
            for j,x in enumerate(values):
                value = '~0' if x==2**64-1 else str(x)
                lines.append(f'\tv[{j}]={value}')
            args = [f'op: {op}', f'step: {7+i}', f'count: {n}', f'flag: {str(flag).lower()}',
                    f'present: {str(present).lower()}']
            args.extend(k+': '+lit(raw.encode()) for k,raw in zip('abch',fields))
            head = ','.join(args)+',v: v.as_slice(),edit state: s.as_mut_slice(),edit dst: d.as_mut_slice()'
            end = ',edit text: t.as_mut_slice(),edit reply: r)'
            if op==3:
                lines.append(f'\tif xcli_catalog_append({head}.take_mut({len(expected)+3}){end} != -1 or r.step!=0: return false')
            lines.append(f'\tif xcli_catalog_append({head}.take_mut({len(expected)+4}){end}!=0: return false')
        lines.append(f'\treturn s[0]=={len(expected)+4} and r.step=={7+i} and r.result==4 and r.head_age_warning==0 and r.text=={8+len(doc.encode())} and d.as_slice().eq_at(4,{lit(expected)})')
        tests.append('\n'.join(lines))
    return '\n'.join(tests)+'\n'


def compare(run,oracle,w):
    run.link(oracle/'catalog_cases.rs','catalog_cases',crates=('exact_toolchain',))
    output=run.run(w/'catalog_cases')
    assert output.encode()==(oracle/'catalog.jsonl').read_bytes()
    run.report['catalog_results']=len(output.splitlines())
