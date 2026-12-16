"""Verify retained samples and the three isolated file replays."""
from collections import Counter
import csv, hashlib, json, os, shutil, sys
from pathlib import Path

oracle = Path(__file__).resolve().parent
src = oracle.parent
root = src.parent
samples = oracle/'samples'
receipt = samples/'inputs.json'

def sha(data):
    return hashlib.sha256(data).hexdigest()

def graph():
    paths = [root/'oracle/source.py',root/'types.lsrk',root/'GROUPS.tsv',
             src/'order',src/'imports.lsrk',src/'check.sh',src/'mutation-survivors.tsv',
             *(src/(s+'.lsrk') for s in (src/'order').read_text().split()),
             *(oracle/n for n in ('graph.py','check.py','vectors.jsonl','edges.lsrk',
                                    'replay.lsrk','fixed.py','sweep.sh','sweep.json','mutation-sweep.tsv')),
             *sorted((oracle/'fixed').glob('*.lsrk')),*sorted(samples.glob('*.tsv')),
             *sorted((root/'vendor/base').glob('*.lsrk'))]
    old = json.loads((oracle/'sweep.json').read_text())
    paths.extend(root/k for k in old['current_graph'])
    return {str(p.relative_to(root)):sha(p.read_bytes()) for p in sorted(set(paths))}

def verify():
    current = json.loads(receipt.read_text())
    assert current['compiler']==os.environ['K_PIN']
    actual = graph()
    expected = current['inputs']
    assert actual==expected, [p for p in actual.keys()|expected.keys() if actual.get(p)!=expected.get(p)]
    old = json.loads((oracle/'sweep.json').read_text())
    assert old['compiler']==current['compiler']
    historical = oracle/'mutation-sweep.tsv'
    assert sha(historical.read_bytes())==old['output_sha256']
    # Appended files and rationales must preserve the exact original prefix.
    for name, digest in old['current_graph'].items():
        data = (root/name).read_bytes()
        if name in ('storage/order','storage/mutation-survivors.tsv'):
            lines = data.splitlines(keepends=True)
            assert any(sha(b''.join(lines[:n]))==digest for n in range(1,len(lines)+1)),name
        else:
            assert sha(data)==digest,name
    def key(r):
        return tuple(r[k] for k in ('file','line','was','became'))
    def rows(path):
        with path.open() as f:
            return list(csv.DictReader(f,delimiter='\t'))
    reasons = {key(r):r['reason'] for r in rows(src/'mutation-survivors.tsv')}
    seen = set()
    counts = Counter()
    files = Counter()
    for path in [historical,*sorted(samples.glob('*.tsv'))]:
        data = rows(path)
        if path!=historical:
            assert len(data)==40 and all(Path(r['file']).stem==path.stem for r in data)
        for r in data:
            code = (root/r['file']).read_text().splitlines()
            assert r['source'].strip()==code[int(r['line'])-1].strip(),r
            files[Path(r['file']).stem]+=1
            assert r['result'] in ('refused','SURVIVED')
            counts[r['result']]+=1
            if r['result']=='SURVIVED':
                assert reasons.get(key(r)),r
                seen.add(key(r))
    assert seen==set(reasons)
    assert set(files)==set((src/'order').read_text().split())
    assert {k for k,v in files.items() if v==6}==set(old['retained']+old['refreshed'])
    assert {k for k,v in files.items() if v==40}=={p.stem for p in (oracle/'fixed').glob('*.lsrk')}
    return dict(compiler=old['compiler'],inputs_sha256=sha(receipt.read_bytes()),
                refused=counts['refused'],equivalent=len(seen),samples=dict(files))

if __name__=='__main__':
    if sys.argv[1:]==['--record']:
        result = dict(compiler=os.environ['K_PIN'],tool=sha(Path(shutil.which('kmutate')).read_bytes()),
                      inputs=graph())
        receipt.write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
    print(verify())
