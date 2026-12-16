import json, os, shutil
from pathlib import Path
import traces
data = Path('oracle/vectors.json')

def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s.encode())+'"'

def tests():
    yield from traces.tests(lit)
    for i,(kind,*a) in enumerate(json.loads(data.read_text())):
        yield f'pub fn test_lo_storage_{i}() -> bool:'
        if kind=='name':
            yield '\tvar dst: FixedArray[u8,256]=fixed_new()'
            yield f'\tlet n=lo_storage_filename(unit: {a[0]}, text: {lit(a[1])}, edit dst: dst.as_mut_slice())'
            yield f'\treturn n=={len(a[2].encode())} and dst.as_slice().eq_at(0,{lit(a[2])})'
        elif kind=='status':
            yield f'\treturn lo_storage_failed({lit(a[0])})=={str(a[1]).lower()}'
        elif kind=='excerpt':
            yield '\tvar dst: FixedArray[u8,32000]=fixed_new()'
            yield f'\tlet n=lo_storage_failure_log(log: {lit(a[0])}, prefix: {lit(a[1])}, edit dst: dst.as_mut_slice())'
            yield f'\treturn n=={len(a[2].encode())} and dst.as_slice().eq_at(0,{lit(a[2])})'
        elif kind=='floor':
            yield f'\treturn lo_storage_minimum()=={a[0]}'
        elif kind=='space':
            yield f'\treturn lo_storage_available(blocks: {a[0]}, size: {a[1]})=={a[2]}'
        elif kind=='walk':
            name,kind,live,boundary,dirs,left,partial,workload,exists=a
            arg='\x02'+'\0'*15+chr(live)+'\0'*7+(name+'\0' if live else '')
            scans,visits,unlinks=workload
            yield f'\treturn lo_storage_fixture(input: {lit(arg)}, name: {lit(name)}, kind: {kind}, boundary: {int(boundary)}, dirs: {dirs}, left: {left}, partial: {partial}, scans: {scans}, visits: {visits}, unlinks: {unlinks}, exists: {int(exists)})'
        elif kind=='window':
            n,head,notice,tail=a
            sample='λ'+'t'*(n-16777216+48)
            yield '\tvar s: FixedArray[u64,64]=fixed_new()'
            yield '\tvar b: FixedArray[u8,64]=fixed_new()'
            yield f'\tlet m=lo_storage_window(output: {lit(sample)}, length: {n}, offset: 4194303, edit s: s.as_mut_slice(), edit b: b.as_mut_slice())'
            if notice=='λ':
                yield f'\treturn m==0 and s[22]=={head+2+tail} and s[23]=={n}'
            else:
                yield f'\treturn m=={len(notice)} and b.as_slice().eq_at(0,{lit(notice)}) and s[22]=={head} and s[23]=={n-tail}'
        else:
            raise ValueError(kind)

def stage(folder):
    for p in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(p,folder)
    process = Path(os.environ.get('LO_STORAGE_POLICY','../process/policy.lsrk'))
    (folder/'process.lsrk').write_text(process.read_text().split('\n',1)[1])

