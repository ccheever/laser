"""Use two consumers of shared.lsrk. Exercise every field in both directions."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def probe(root, work, module="shared.lsrk"):
    work.mkdir(exist_ok=True,parents=True)
    shutil.copy(root / module, work / module)
    records = {}
    for line in (work / module).read_text().splitlines():
        if line.startswith('pub record '):
            name = line.split()[2].rstrip(':')
            records[name] = []
        elif line.startswith('\t'):
            field, kind = line.strip().split(': ')
            records[name].append((field, kind))
    assert records
    imports = f'from "{module}" import ' + ', '.join(records)
    defs = [imports]
    calls = []
    functions = []
    for i, (rec, fields) in enumerate(records.items()):
        make = f'xcli_make_{i}'
        read = f'xcli_read_{i}'
        values = [(key, -(j+1) if kind.startswith('i') else j+1)
                  for j, (key,kind) in enumerate(fields)]
        constructor = rec+'('+', '.join(f'{k}: {v}' for k,v in values)+')'
        match = ' and '.join(f'r.{k}=={v}' for k,v in values)
        defs.extend([f'pub fn {make}() -> {rec}:', '\treturn '+constructor,
                     f'pub fn {read}(r: {rec}) -> bool:', '\treturn '+match])
        edit=f'xcli_edit_{i}'
        rows=f'xcli_rows_{i}'
        store=f'xcli_store_{i}'
        defs.extend([f'pub fn {edit}(edit r: {rec}) -> bool:',
                     *[f'\tr.{k}={v*2}' for k,v in values],'\treturn true',
                     f'pub fn {rows}(src: Slice[{rec}], edit dst: Slice[{rec}]) -> bool:',
                     '\tif src.len==0 or dst.len==0: return false','\tdst[0]=src[0]','\treturn true',
                     f'pub fn {store}(edit a: Arena[{rec}], r: {rec}) -> bool:',
                     '\treturn a.push(r)'])
        functions.extend([make,read,edit,rows,store])
        changed=' and '.join(f'r.{k}=={v*2}' for k,v in values)
        calls.extend([f'pub fn xcli_copy_{i}(src: Slice[{rec}], edit dst: Slice[{rec}]) -> bool:',
                      f'\treturn {rows}(src:, edit dst:)',
                      f'pub fn test_xcli_{i}() -> bool:', f'\tvar r={make}()',
                      f'\tif not ({match} and {read}({constructor})): return false',
                      f'\tvar a: Arena[{rec}]=arena_new(1024)',
                      f'\tif not {store}(edit a:,r:): return false','\tif a.len!=1: return false',
                      f'\tif not {edit}(edit r:): return false',
                      f'\tvar src: FixedArray[{rec},1]=fixed_new()',
                      f'\tvar dst: FixedArray[{rec},1]=fixed_new()',
                      '\tsrc[0]=a.at(0)',
                      f'\tif not xcli_copy_{i}(src: src.as_slice(), edit dst: dst.as_mut_slice()): return false',
                      f'\treturn {read}(dst[0]) and {changed}'])
    (work / 'provider.lsrk').write_text('\n'.join(defs)+'\n')
    use = 'from "provider.lsrk" import ' + ', '.join(functions)
    (work / 'client.lsrk').write_text('\n'.join([imports,use]+calls)+'\n')
    def check(*args):
        result = subprocess.run([os.environ['LASER'], *args, '--json'], cwd=work,
                                capture_output=True, text=True)
        if result.returncode:
            raise ValueError(result.stdout[:2200]+result.stderr[:900])
        output=json.loads(result.stdout)
        assert output['ok']
        return output
    test = check('test','client.lsrk')
    assert test['test_report_version']==2 and not test['entry_errors']
    assert [(e['path'],e['status']) for e in test['entries']]==[('client.lsrk','complete')]
    assert len(test['entries'][0]['tests'])==test['passed']+test['failed']
    assert test['passed'] == len(records) and not test['fuel_exhausted']
    return dict(records=list(records), fields=sum(map(len, records.values())),
                tests=test['passed'], arms=test['arms'])


if __name__ == '__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        print(json.dumps(probe(Path.cwd(),Path(temp)),indent=2))
