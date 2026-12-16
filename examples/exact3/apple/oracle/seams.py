"""Test each published Apple seam from a different K module."""
import csv, hashlib, json, os, shutil, subprocess, sys
from pathlib import Path
from test_reports import checked

root = Path(__file__).resolve().parents[1]
base = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'apple-shared'
laser = os.environ['LASER']

def read(path):
    with (root/path).open() as f:
        return list(csv.DictReader(f, delimiter='\t'))

def check_publications(names, paths, waiting):
    import re
    exports=(root/'EXPORTS.md').read_text()
    notes=(root/'LEAD-NOTES.md').read_text().split('## Imports by group\n',1)[1]
    needs=(root/'NEEDS.md').read_text()
    for name in re.findall(r'^pub record (\w+):',(root/'types.lsrk').read_text(),re.M):
        assert '`'+name+'`' in exports, name
    declarations=r'^pub (?:record \w+:\n(?:\t[^\n]+\n)+|fn [^\n]+:\n(?:\trequires [^\n]+\n)?)'
    for module in names:
        source=(root/'shared'/(module+'.lsrk')).read_text()
        expected=''.join(re.findall(declarations,source,re.M))
        section=exports.split('## '+module+'\n',1)[1].split('\n## ',1)[0]
        assert expected and section.split('```text\n',1)[1].split('```',1)[0]==expected,module
        assert 'shared/tests/'+module+'.lsrk' in section
    for path,(group,size) in paths.items():
        assert f'`{path}` ({size})' in needs,path
        if path not in waiting: continue
        section=notes.split('## '+group.capitalize()+'\n',1)[1].split('\n## ',1)[0]
        assert f'`{path}` ({size})' in section,path
        for mod in waiting[path]:
            if 'shared/'+mod+'.lsrk' not in section:
                # An unimplemented interface may have a designated future module.
                assert any(s['state']=='open' and path in s['rows waiting'].split(',')
                           for s in read('SEAMS.tsv')),(path,mod)
    for line in needs.splitlines():
        if not line.startswith('| `exact-'):continue
        cells=[part.strip() for part in line.strip('|').split('|')]
        refs=re.findall(r'`(apple/[^\x60]+\.rs)` \((\d+)\)',cells[3])
        assert refs and len(refs)==len(set(refs)) and sum(paths[p][1] for p,n in refs)==int(cells[4])
        assert all(paths[p][1]==int(n) for p,n in refs)

def inventory():
    groups = read('GROUPS.tsv')
    paths = {}
    for group in groups:
        name = group['group']
        with (root/('' if name == 'lead' else name)/'coverage.csv').open() as f:
            for row in csv.DictReader(f):
                if row['status'] in ('partial','untouched'):
                    paths[row['rust_path']] = (name, int(row['rust_lines']))
    seams = read('SEAMS.tsv')
    assert list(seams[0])==['seam','kind','rows waiting','lines waiting','state']
    owners = {s['seam']:s['module'] for s in read('shared/owners.tsv')}
    assert len(seams)==len(owners) and {s['seam'] for s in seams}==set(owners)
    waiting = {}
    sizes = []
    for item in seams:
        assert item['kind'] in ('storage','payload','map','object','callback')
        assert item['state'] in ('open','published','adopted')
        refs = item['rows waiting'].split(',') if item['rows waiting'] else []
        assert refs==sorted(set(refs)) and (refs or item['state']=='adopted')
        sizes.append(sum(paths[path][1] for path in refs))
        assert sizes[-1]==int(item['lines waiting']), item['seam']
        for path in refs:
            waiting.setdefault(path,set()).add(owners[item['seam']])
    assert sizes==sorted(sizes,reverse=True)
    seen = set()
    for row in read('shared/waiting.tsv'):
        path = row['rust_path']
        assert path not in seen and paths[path][0] == row['group'], path
        seen.add(path)
        assert row['seams'].split(',') == sorted(waiting[path]), path
    assert seen==set(waiting)
    external = {'apple/tests/source_contract.rs','apple/src/no_std_rt.rs',
                'apple/src/mac_markdown.rs','apple/src/settings/tests.rs'}
    assert set(paths)-seen == external
    names = list(dict.fromkeys(owners[s['seam']] for s in seams))
    assert {p.stem for p in (root/'shared').glob('*.lsrk')} == set(names)
    check_publications(names, paths, waiting)
    return names, len(seen), sum(paths[p][1] for p in seen)

def prepare(name, mode):
    folder = base/mode/name
    if folder.exists(): shutil.rmtree(folder)
    folder.mkdir(parents=True)
    for source, dest in [('types.lsrk','types.lsrk'),('shared/'+name+'.lsrk',name+'.lsrk'),
                         ('shared/tests/'+name+'.lsrk','client.lsrk'),
                         ('oracle/shared_mutant.py','mutant.py'),('oracle/wasm.js','wasm.js')]:
        shutil.copyfile(root/source, folder/dest)
    return folder

def gesture_sample(cwd):
    # Use the group's existing cache format and runner. Recompute its
    # fingerprints in the disposable copy before staging the exact TSVs.
    # Include the lead replay extensions in the disposable client digest.
    import runpy
    # The group's fixed-vector Wasm replay is the cheap first stage.
    # Only its survivors also need the native and interpreter arms.
    runner=cwd/'oracle/mutations.py'
    script=runner.read_text()
    original="'--run','python3 -B oracle/fault.py'"
    if script.count(original)!=1: raise ValueError('Check gesture mutation command')
    # The lead adds memory-pressure vectors just for store. Select
    # matching sections of both drivers with the group's own parser.
    for base,extra in [('boundary.lsrk','gesture_store.lsrk'),('wasm.mjs','gesture_store.mjs')]:
        with (cwd/'oracle'/base).open('ab') as stream:
            stream.write((root/'oracle'/extra).read_bytes())
    stage='(audit/"oracle/boundary.lsrk").write_bytes(boundaries(name))'
    for old,new in [
        ('def boundaries(name):','def boundaries(name,source="oracle/boundary.lsrk"):'),
        ('Path("oracle/boundary.lsrk").read_bytes().split(marker)','Path(source).read_bytes().split(marker)'),
        ('boundaries(name) if p=="oracle/boundary.lsrk"','boundaries(name,p) if p in ("oracle/boundary.lsrk","oracle/wasm.mjs")'),
        (stage,stage+'\n        (audit/"oracle/wasm.mjs").write_bytes(boundaries(name,"oracle/wasm.mjs"))')]:
        if script.count(old)!=1:raise ValueError('Check gesture section selection')
        script=script.replace(old,new)
    runner.write_text(script.replace(original,
        "'--fast','python3 -B oracle/fault.py','--run','python3 -B oracle/fault.py native'"))
    fault=cwd/'oracle/fault.py'
    with fault.open('a') as f:
        f.write("""
    import subprocess,sys
    if sys.argv[1:]==['native']:
        subprocess.run([os.environ['LASER'],'test',Path(here)/'traces.lsrk',
                        '--native-timeout-ms','3600000','--json'],check=True)
""")
    path=root/'gestures/evidence.json'
    record=json.loads(path.read_text()) if path.exists() else {}
    samples=[json.loads((root/'oracle/gesture-sweeps.json').read_text()),record]
    replays=[s.get('rung2',{}) for s in samples if s.get('rust_pin')==os.environ['EXACT3_PIN']]
    cache=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'apple-gestures/sweeps'
    cache.mkdir(exist_ok=True,parents=True)
    before=Path.cwd()
    try:
        os.chdir(cwd)
        audit=runpy.run_path('oracle/mutations.py')
        names=audit['names']
        # The writer can publish new K or change a sweep before its next
        # report lands. Leave those inputs to the group's own runner.
        fresh=[]
        imported={}
        for name in names:
            key=audit['fingerprint'](name)
            saved=cache/(key+'.json')
            pin=os.environ['K_PIN']
            if saved.exists() and json.loads(saved.read_text())['pin']!=pin:
                saved.rename(cache/(key+'.previous'))
            for replay in replays:
                meta=replay.get('mutation_provenance',{}).get(name,{})
                if (meta.get('pin'),meta.get('seed'),meta.get('limit'),meta.get('inputs'))==(
                        pin,audit['seed'],audit['limit'],key):
                    break
            else:
                fresh.append(name)
                continue
            imported[name]=meta
            lines=replay['mutations'][name]
            raw='\n'.join(lines)+'\n'
            assert meta['seed']==audit['seed'] and meta['limit']==audit['limit']
            assert meta['inputs']==key and meta['result']==audit['digest'](raw.encode()), name
            assert len(lines)==meta['limit']+1
            assert all(row.split('\t')[0]==name+'.lsrk' and row.split('\t')[5]=='refused'
                       for row in lines[1:])
            (cache/(key+'.json')).write_text(json.dumps(dict(meta,tsv=raw)))
    finally:
        os.chdir(before)
    return dict(reused=bool(imported),files=imported,group_runner=fresh,seed=audit['seed'],limit=audit['limit'])

def digest(folder):
    return {f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(folder.iterdir())
            if f.suffix in ('.lsrk','.py','.js')}

def save_sample(name):
    folder = base/'samples'/name
    dest = root/'oracle/shared'/(name+'.json')
    rows = read(folder.parent/(name+'.tsv'))
    assert len(rows)==12 and all(row['result']=='refused' for row in rows)
    evidence = dict(compiler=os.environ['K_PIN'], inputs=digest(folder), seed=1, trials=rows)
    dest.write_text(json.dumps(evidence,indent=2)+'\n')

def sample(names):
    for name in names:
        if name not in [s['module'] for s in read('shared/owners.tsv')]: raise ValueError(name)
        folder = prepare(name, 'samples')
        dest = folder.parent/(name+'.tsv')
        dest.unlink(missing_ok=True)
        run = subprocess.run(['kmutate',name+'.lsrk','--root','.', '--run','python3 -B mutant.py',
                              '--max','12','--seed','1','--jobs','2','--timeout','90','--out',dest], cwd=folder)
        rows = read(dest)
        assert run.returncode in (0,1) and rows
        assert all(row['result'] in ('refused','SURVIVED') for row in rows)
        print(name, len(rows), 'trials', flush=True)
        save_sample(name)

def check():
    names, paths, lines = inventory()
    results = {}
    for name in names:
        folder = prepare(name, 'checks')
        env = dict(os.environ)
        if sys.platform == 'darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        result = checked(subprocess.check_output([laser,'test','client.lsrk','--json','--native-timeout-ms','3600000'], cwd=folder, env=env), ['client.lsrk'])
        assert result['ok'] and result['passed'] == (folder/'client.lsrk').read_text().count('pub fn test_apple_') > 0
        result.pop('elapsed_ms',None)
        subprocess.run([sys.executable,'-B','mutant.py'], cwd=folder, check=True)
        sample = json.loads((root/'oracle/shared'/(name+'.json')).read_text())
        assert sample['inputs']==digest(folder), 'Resample edited module '+name
        assert len(sample['trials'])==12 and all(t['result']=='refused' for t in sample['trials'])
        results[name] = dict(native=result, wasm=result['passed'],
                             sampled_on=sample['compiler'], refused=len(sample['trials']),
                             sha256=hashlib.sha256((folder/(name+'.lsrk')).read_bytes()).hexdigest())
    return dict(modules=results, waiting_paths=paths, waiting_lines=lines)

if __name__ == '__main__':
    if sys.argv[1:2] == ['mutate'] and sys.argv[2:]: sample(sys.argv[2:])
    elif len(sys.argv)==1: print(json.dumps(check()))
    else: sys.exit('usage: python3 -B oracle/seams.py [mutate changed_module ...]')
