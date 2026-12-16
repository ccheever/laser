"""Replay the Rust link callback after every event, including retries."""
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
table = here/'collect.tsv'

def harvest(tree, work):
    src = tree/'cli/src/ops'
    raw = (src/'check.rs').read_text()
    callback = raw.split('links.admit_on(admission_host, &plan, |id, key| {')[1].split('});')[0]
    alias = (src/'check_admit.rs').read_text().split('pub(super) type Sites')[1].split(';')[0]
    (work/'callback.rs').write_text('type Sites'+alias+';\n'+
        'fn collect(admission_sites:&mut Sites,id:AdmissionSite,key:&str){'+callback+'}\n')
    (work/'collect.rs').write_bytes((here/'collect.rs').read_bytes())
    subprocess.run(['rustc','--edition=2021','-O','collect.rs'],cwd=work,check=True)
    return subprocess.check_output([work/'collect'],cwd=work)

def replay():
    parts = [(here/'collect_edges.lsrk').read_text(),
             'pub fn test_xcli_admission_events() -> bool:',
             '\tvar keys: FixedArray[u8, 64]=fixed_new()',
             '\tvar rows: FixedArray[u32, 96]=fixed_new()',
             '\tvar s=xcli_site_new()']
    def literal(raw):
        return 'b"'+''.join('\\x%02x'%v for v in raw)+'"'
    for line in table.read_text().splitlines():
        key,site,keys,rows = line.split('\t')
        data = b''.join(struct.pack('<I',int(v)) for v in rows.split(','))
        a,b,c = site.split(',')
        parts.append(f'\tif not xcli_a_event(key: {literal(bytes.fromhex(key))},tag: {a},a: {b},b: {c},expected: {literal(bytes.fromhex(keys))},words: {literal(data)},edit s:,edit keys: keys.as_mut_slice(),edit rows: rows.as_mut_slice()): return false')
    return '\n'.join(parts+['\treturn true',''])

if __name__ == '__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        work = Path(tmp)
        if 'k' not in sys.argv:
            stock = harvest(Path(os.environ['RUST_TREE']),work)
            if 'capture' in sys.argv and not table.exists():
                table.write_bytes(stock)
            assert stock == table.read_bytes()
        provider = here.parents[1]/'shared/admission_sites.lsrk'
        (work/provider.name).write_bytes(provider.read_bytes())
        source = (here.parent/'site_map.lsrk').read_text()
        (work/'events.lsrk').write_text(source+'\n'+replay())
        result = subprocess.check_output([os.environ['LASER'],'test','events.lsrk','--json'],cwd=work)
        print(result.decode())
        report = json.loads(result)
        assert report['ok'] and report['passed'] and report['entries'][0]['status']=='complete'
