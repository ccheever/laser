"""Hash the complete mutation inputs and run only invalidated trials."""
import csv, gzip, hashlib, json, os, re, shutil, subprocess
from pathlib import Path
from join import assemble
from vectors import diagnostics, replay_tests, read, tests

SAMPLES = 10
SEED = 7

def digest(data):
    return hashlib.sha256(data).hexdigest()

def hash_file(p):
    return digest(Path(p).read_bytes())

def executable():
    return [f for f in Path('order').read_text().split() if f not in ('declarations.lsrk','escapes.lsrk')]

def cases():
    return read(gzip.decompress(Path('oracle/vectors.jsonl.gz').read_bytes())) + list(diagnostics())

def harness(code):
    names = re.findall(r'^pub fn (test_cli_\w+)\(\)',code,re.M)
    assert names and len(set(names)) == len(names)
    lines = ['','pub fn audit_main() -> u32:', '\tfacets fuel']
    lines.extend(f'\tif not {name}(): return {i}' for i,name in enumerate(names,1))
    return code+'\n'.join(lines+['\treturn 0',''])

def fast(file, data):
    # Replay only the affected writer family. The protocol clients have
    # their own private fixtures instead of whole declaration vectors.
    kinds = {'module_rust':{16}, 'substitute':{16}, 'typescript':{17,20},
             'summary':{17,20}, 'tools':{17,20}, 'diagnostics':{21},
             'rust':set(range(16))|{18,19}, 'reach':set(range(16))|{18,19}}
    stem = Path(file).stem
    if stem in ('editor','driver','requests'):
        return harness(Path('oracle/protocol.lsrk').read_text())
    subset = [r for r in data if r[1] in kinds.get(stem, range(22))]
    return harness(''.join(tests(subset)))

def stage(work, folder):
    d=work/folder
    if d.exists(): shutil.rmtree(d)
    d.mkdir(parents=True)
    files=Path('order').read_text().split()
    (d/'header').write_text(assemble(d,[]))
    for f in files: shutil.copyfile(f,d/f)
    shutil.copyfile('oracle/trial.py',d/'trial.py')
    (d/'order').write_text(' '.join(files))
    (d/'all').write_text(harness(replay_tests(cases())))
    return d

def identity(work):
    d=stage(work,'audit_inputs')
    inputs = [Path('order'), *map(Path,Path('order').read_text().split()),
              *Path('vendor').rglob('*.lsrk'), Path('../shared.lsrk')]
    for f in sorted(d.glob('lead_*.lsrk')):
        inputs.append(Path('../shared')/f.name[5:])
    inputs.extend(Path('oracle')/f for f in ('vectors.jsonl.gz','errors.tsv','fields.tsv',
                  'protocol.lsrk','mutations.py','audit.py','trial.py','directed.py','vectors.py','join.py','harvest.rs'))
    hashes={str(p):hash_file(p) for p in sorted(inputs)}
    return dict(compiler=os.environ['K_PIN'], inputs=hashes, joined_header=hash_file(d/'header'),
                replay=hash_file(d/'all'), samples=SAMPLES, seed=SEED)

def run(work):
    d=stage(work,'sampled')
    data=cases()
    limits=work/'limits.jsonl'
    limits.write_text('')
    prefix='if [ -n "${EMIT_SHELL_INIT:-}" ]; then . "$EMIT_SHELL_INIT"; fi; exec python3 -B trial.py '
    for file in executable():
        (d/'fast').write_text(fast(file, data))
        dest=work/(file+'.tsv')
        dest.unlink(missing_ok=True)
        args=['kmutate',file,'--root','.','--max',str(SAMPLES),'--seed',str(SEED),
              '--jobs','1','--fast',prefix+'fast','--run',prefix+'all','--out',str(dest)]
        print(' '.join(args),flush=True)
        rc=subprocess.call(args,cwd=d,env={**os.environ,"EMIT_SAMPLE":file})
        if rc not in (0,1) or not dest.exists(): raise RuntimeError(file)

        with dest.open() as inp: rows=list(csv.DictReader(inp,delimiter='\t'))
        for r in rows: r['execution_limit']=''
        for line in limits.read_text().splitlines():
            name,phase,seconds,delta=json.loads(line)
            if name!=file: continue
            [(number,changed)]=delta
            matches=[r for r in rows if int(r['line'])==number and r['became'] in changed]
            assert len(matches)==1 and matches[0]['result']=='refused',line
            matches[0]['execution_limit']=f'{phase} {seconds}s'
            print('execution limit',file,number,phase,seconds,flush=True)
        with dest.open('w') as out:
            writer=csv.DictWriter(out,fieldnames=list(rows[0]),delimiter='\t',lineterminator='\n')
            writer.writeheader()
            writer.writerows(rows)

def results(paths):
    rows=[]
    for path in paths:
        with path.open() as stream: rows.extend(csv.DictReader(stream,delimiter='\t'))
    assert len(rows)==len(executable())*SAMPLES
    for file in executable(): assert sum(r['file']==file for r in rows)==SAMPLES
    with Path('mutation-survivors.tsv').open() as stream:
        known={tuple(row[:4]) for row in list(csv.reader(stream,delimiter='\t'))[1:] if row[4]}
    equivalent=[r for r in rows if r['result']=='SURVIVED' and
                tuple(r[k] for k in ('file','line','was','became')) in known]
    unexpected=[r for r in rows if r['result']!='refused' and r not in equivalent]
    return rows, dict(attempted=len(rows), refused=sum(r['result']=='refused' for r in rows),
                      equivalent=equivalent, survivors=unexpected)

if __name__=='__main__':
    run(Path(os.environ['EMIT_WORK']))
