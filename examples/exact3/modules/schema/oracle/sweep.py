"""Keep pinned historical results distinct from newly generated samples."""
from collections import defaultdict
import csv, hashlib, json, os, re
from pathlib import Path


def fingerprints(sources, vectors, replay, limits):
    by_job = defaultdict(hashlib.sha256)
    for row in vectors:
        # The test number can change when an unrelated entry gains vectors.
        by_job[row[0]].update(replay(0, row).encode())
    boundaries = dict(re.findall(r'(?ms)^pub fn test_ms_limit_(\w+)\(\).*?\n(.*?)(?=\n\n|\Z)', limits))
    result = {}
    for file, source in sources.items():
        h = hashlib.sha256(source)
        for name in re.findall(rb'(?m)^pub fn ms_(\w+)\(', source):
            h.update(by_job[name.decode()].digest())
        h.update(boundaries.get(Path(file).stem, '').encode())
        result[file] = h.hexdigest()
    return result


def digest(data):
    return hashlib.sha256(data).hexdigest()


def hashes(paths):
    return {str(name):digest(Path(name).read_bytes()) for name in paths}


def stamp(value):
    return digest(json.dumps(value,sort_keys=True,separators=(',',':')).encode())


def inputs(paths, named=False):
    scripts=['order','mutants.py','selection.py','replay.py','boundaries.lsrk','vectors.jsonl']
    scripts+=['mutations'] if named else ['fast.py','fault.py','faults.sh','equivalence.py']
    return dict(compiler_pin=os.environ['K_PIN'],sources=hashes(paths),
                harness=hashes(['oracle/'+name for name in scripts]))


def plan(paths, vectors, replay, limits):
    files={p:Path(p).read_bytes() for p in paths if not p.startswith('vendor/')}
    keys=fingerprints(files,vectors,replay,limits)
    # Imported history is reported separately, at its original compiler
    # pins. Never call a previous compiler's result a current run.
    history=json.loads(Path('oracle/prior-trials.json').read_text())
    same_shared=hashes(history['shared'])==history['shared']
    current=inputs(paths)
    path=Path('oracle/sampled.json')
    saved=json.loads(path.read_text()) if path.exists() else {}
    reusable=saved.get('inputs')==current
    changed, retained, measured=[],{},{}
    for file,key in keys.items():
        prior=history['files'].get(file)
        if reusable and file in saved['files']:
            measured[file]=saved['files'][file]
        elif same_shared and prior and prior['key']==key:
            retained[file]=prior
        else:
            changed.append(file)
    return sorted(changed),retained,measured,current


def matches(row,after):
    # kmutate sorts the TSV by source line, whereas jobs finish out of
    # order. Two changes can even refer to the same line.
    src=Path(row['file']).read_text().splitlines()[int(row['line'])-1]
    assert src.strip()==row['source'].strip()
    new='' if row['became']=='(removed)' else row['became']
    for m in re.finditer(re.escape(row['was']),src):
        candidate=src[:m.start()]+new+src[m.end():]
        if candidate.split()==after.split():
            return True
    return False


def collect(out,changed):
    from equivalence import reason
    results={}
    if not changed:return results
    log=[s.split() for s in (out/'outcomes').read_text().splitlines()]
    for file in changed:
        with (out/(file+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        outcomes=[r for r in log if r[0]==file]
        assert len(rows)==8,(file,rows)
        record=dict(compiler_pin=os.environ['K_PIN'],refused=[],equivalent=[],rejected_syntax=[])
        for row in rows:
            assert row['file']==file
            site=dict(line=int(row['line']),old=row['was'],new=row['became'])
            if row['result']=='SURVIVED':
                explanation=reason(row)
                assert explanation,row
                record['equivalent'].append(dict(**site,reason=explanation))
                continue
            assert row['result']=='refused',row
            index=next((i for i,r in enumerate(outcomes) if r[1]==row['line'] and len(r)==7
                        and matches(row,bytes.fromhex(r[5]).decode())),None)
            assert index is not None,(row,outcomes)
            r=outcomes.pop(index)
            if r[2]=='invalid-range':
                assert '..<' in row['source'] and (row['was'],row['became'])==('<','<=')
                record['rejected_syntax'].append(dict(**site,reason="expected exclusive upper bound '..<'"))
            else:
                assert r[2]=='failed' and 0<int(r[3])<=int(r[4]),r
                record['refused'].append(dict(**site,failed=int(r[3]),witness=r[6]))
        assert not outcomes and record['refused'],(file,outcomes)
        results[file]=record
    return results


def report(retained,measured,changed,current):
    for file,record in measured.items():
        assert record['compiler_pin']==current['compiler_pin'] and record['refused']
        assert sum(len(record[k]) for k in ['refused','equivalent','rejected_syntax'])==8
    return dict(seed=1,limit_per_edited_file=8,jobs=2,files=len(retained)+len(measured),
                inputs_sha256=stamp(current),rerun=changed,
                samples=measured,historical=retained,
                no_candidates=[f for f,r in retained.items() if not r['refused']])
