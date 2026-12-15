"""Use two consumers of shared.lsrk. Exercise every field in both directions."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def probe(root, work):
    work.mkdir(exist_ok=True,parents=True)
    shutil.copy(root / 'shared.lsrk', work / 'shared.lsrk')
    records = {}
    for line in (work / 'shared.lsrk').read_text().splitlines():
        if line.startswith('pub record '):
            name = line.split()[2].rstrip(':')
            records[name] = []
        elif line.startswith('\t'):
            field, kind = line.strip().split(': ')
            records[name].append((field, kind))
    assert records
    imports = 'from "shared.lsrk" import ' + ', '.join(records)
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
        functions.extend([make,read])
        calls.extend([f'pub fn test_xcli_{i}() -> bool:', f'\tlet r={make}()',
                      f'\treturn {match} and {read}({constructor})'])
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
    assert test['passed'] == len(records) and not test['fuel_exhausted']
    return dict(records=list(records), fields=sum(map(len, records.values())),
                tests=test['passed'], arms=test['arms'])


if __name__ == '__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        print(json.dumps(probe(Path.cwd(),Path(temp)),indent=2))
