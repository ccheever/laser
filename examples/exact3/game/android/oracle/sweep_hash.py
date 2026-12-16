"""Bind each saved mutation campaign to its exact implementation and oracle."""
from hashlib import sha256
from pathlib import Path
import json

index=Path('oracle/sweeps/index.json')
def signature(stem,pin):
    group={'lifecycle':'dispatch','target':'vulkan','carrier':'pump','outputs':'host'}.get(stem,stem)
    files=[Path(stem+'.lsrk'),Path('oracle/sweeps/'+stem+'.tsv')]
    for suffix in ['.lsrk','.bin']:
        if group!='product' or suffix!='.bin': files.append(Path('oracle/'+group+suffix))
    if stem!=group and Path('oracle/'+stem+'.lsrk').exists():
        files.append(Path('oracle/'+stem+'.lsrk'))
    if stem=='target': files.append(Path('vulkan.lsrk'))
    if stem=='ring': files.append(Path('hosted.lsrk'))
    if stem=='files': files.extend([Path('readings.lsrk'),Path('oracle/readings.lsrk'),Path('oracle/readings.bin')])
    if stem=='contacts': files.append(Path('oracle/contacts-invalid.lsrk'))
    if stem=='outputs': files.extend([Path('host.lsrk'),Path('oracle/outputs-invalid.lsrk')])
    files.extend(sorted(f for f in Path('vendor').rglob('*') if f.is_file()))
    h=sha256(pin.encode())
    for f in files:
        h.update(str(f).encode()+b'\0'+sha256(f.read_bytes()).digest())
    return {'pin':pin,'sha256':h.hexdigest()}

def verify(stem,pin):
    expected=json.loads(index.read_text())[stem]
    assert expected==signature(stem,pin),f'Rerun kmutate for {stem}'
    return expected

if __name__=='__main__':
    import sys,os
    rows=json.loads(index.read_text()) if index.exists() else {}
    for stem in sys.argv[1:]:
        rows[stem]=signature(stem,os.environ['LASER_PIN'])
    index.write_text(json.dumps(rows,sort_keys=True,indent=2)+'\n')

# A second lock covers the full input of the fast stage, including
# shared declarations and dependent replay suites. Preserve the earlier
# per-campaign hashes and pins so the original reports remain auditable.
def replay_signature(stem, source, invalid, driver):
    h=sha256()
    for data in [Path('check.sh').read_bytes(), driver.encode(),
                 Path('types.lsrk').read_bytes(), source.encode(),invalid.encode()]:
        h.update(sha256(data).digest())
    return h.hexdigest()
