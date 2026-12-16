"""Rebuild the holds group without writing other groups' evidence."""
import csv
import json
import os
from pathlib import Path
import re
import runpy
import sys

root = Path('holds')
here = root/'oracle'
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
mode = next(iter(sys.argv[1:]), '')
if mode not in ('audit','join'):
    rust = Path(os.environ['RUST_TREE']).resolve()
folders = {'lending':'holds-lending','audit':'holds-audit','bench':'holds-benchmark', 'delivery':'holds-delivery', 'join':'holds-join'}
work = target.parent/folders.get(mode, 'holds-check')
work.mkdir(parents=True, exist_ok=True)
os.environ.setdefault('LANE_ROOT', str(work))
os.environ['TMPDIR'] = str(work)
# The local adapter.py has the same name as the lead's adapter package.
sys.path[0] = str(Path('oracle').resolve())
import run as driver
from dependencies import VENDOR, verify_snapshots
from records import stage as stage_shared, with_operations
from run import run, join, generate, laser, verify, report, digest
from owners import check_owner
from groups import coverage

driver.work = work
overlay = runpy.run_path(str(here/'adapter/integration.py'))
write = overlay['write']
cargo = ['--offline','--locked']


def package(tree, folder):
    folder.mkdir(exist_ok=True)
    manifest = Path('oracle/Cargo.toml').read_text().split('[[bin]]')[0]
    manifest = manifest.replace('../../../../../../rust/', str(tree)+'/')
    for name in ('main','generated','bench'):
        manifest += f'[[bin]]\nname="{name}"\npath="{name}.rs"\n'
    write(folder/'Cargo.toml', manifest)
    write(folder/'Cargo.lock', Path('oracle/Cargo.lock').read_text())
    for name in ('main','generated','bench','harvest','observe'):
        file = here/(name+'.rs')
        if file.exists():
            write(folder/file.name, file.read_text())
    tests = rust/'game/store/tests'
    for name, stop in [('tools','/// The source line'), ('fallback','#[test]')]:
        text = (tests/(name+'.rs')).read_text()
        path = work/(name+'.rs')
        write(path, text[text.index('use exact_game_data'):text.index(stop)])
        os.environ['STORE_'+name.upper()] = str(path)
    for name in ('advice','observations'):
        data = (Path('oracle/holds')/(name+'.rs')).read_text()
        data = data.replace('env!("LANE_ROOT")','env!("RUST_TREE")').replace('/rust/game/', '/game/')
        write(folder/(name+'.rs'),data)
    write(folder/'bytes.rs',Path('oracle/bytes.rs').read_text()+'\n'+(here/'review/notice.rs').read_text())
    return folder


def harvest():
    folder = package(rust,work/'oracle')
    os.environ['HOLD_VECTORS'] = str(work/'holds.csv')
    os.environ['CARGO_TARGET_DIR'] = str(work/'harvest-target')
    raw = run('cargo','run',*cargo,'--quiet','--bin','main',cwd=folder)
    write(work/'vectors.csv', raw)
    advice = ''.join(s for s in Path('oracle/base/vectors.csv').read_text().splitlines(True)
                     if s.startswith('advice,'))
    assert raw==(here/'vectors.csv').read_text()+advice, 'Stock replay answers changed'
    assert (work/'holds.csv').read_bytes()==Path('oracle/holds/vectors.csv').read_bytes()
    return raw


def stage(directory,source):
    # The joined provider also declares drop and projection functions.
    # Only their module needs those records when we import the scalar edit.
    names=stage_shared(directory,source)
    staged=directory/source.name
    text=staged.read_text()
    for name in ('GsHandle','GsProjection'):
        line=f'from "fields.lsrk" import {name}\n'
        if line in text and text.count(name)==1:
            text=text.replace(line,'')
            names.remove(name)
    write(staged,text)
    return names


def build():
    driver.stage=stage
    code = join(with_operations([*VENDOR, Path('types.lsrk'),
                 *sorted(p for p in Path('shared').glob('*.lsrk') if not p.name.endswith('_test.lsrk')),
                 root/'guard.lsrk',root/'conditional.lsrk',root/'presence.lsrk',root/'location.lsrk',root/'refusal.lsrk',root/'notice.lsrk',Path('save/column_codec.lsrk')]))
    unit = work/'store.lsrk'
    write(unit,code)
    driver.build(unit)
    assert 'gs_set_if_neq' in report['native_imports']
    return code


def test(path,count,reject=False):
    result = json.loads(run(laser,'test',path,'--json',reject=reject))
    assert len(result['entries'])==1 and result['entries'][0]['status']=='complete',result
    assert result['ok']!=reject and result['failed' if reject else 'passed']==count,result
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    return result['arms']


def portable(code,raw):
    tests, counts = generate(raw)
    for label in ('notice','offset'):
        tests[label]=(here/('review/'+label+'.lsrk')).read_text().replace('pub fn test_gs_', '@export_abi\npub fn test_gs_')
    tests['conditional']=(here/'conditional/replay.lsrk').read_text().replace('pub fn test_gs_', '@export_abi\npub fn test_gs_')
    helpers = join([here/'replay.lsrk','oracle/holds/advice.lsrk'])
    path = work/'replay.lsrk'
    path.write_text(code+'\n'+helpers+'\n'+'\n'.join(tests.values()))
    stage(work/'native',path)
    suite = work/'native'/path.name
    info = dict(vectors=counts, sha256=digest(raw), tests=len(tests), arms=test(suite,len(tests)))
    wasm = work/'replay.wasm'
    run(laser,'build',suite,'--target=wasm32','--release','--lean','-o',wasm)
    info['wasm_tests']=int(run('node','oracle/wasm.js',wasm))
    assert info['wasm_tests']==len(tests)
    info['rejected']=[]
    lines=(here/'mutations.tsv').read_text().splitlines()
    lines.extend((here/'review/mutations.tsv').read_text().splitlines())
    lines.extend(s for s in Path('oracle/base/mutations.tsv').read_text().splitlines()
                 if s.startswith('advice\t'))
    for line in lines:
        label,name,old,new=line.split('\t')
        assert code.count(old)==1, (old,code.count(old))
        mutant=work/(name+'.lsrk')
        mutant.write_text(code.replace(old,new)+'\n'+helpers+'\n'+tests[label])
        test(mutant,1,True)
        info['rejected'].append(name)
    return info


def generated():
    table = (rust/'game/store/src/refusal.rs').read_text()
    table = table[table.index('macro_rules! refusals'):table.index('/// What took a refused hold')]
    tags = re.findall(r'^    \w+\(read_id:.*?= "(E[0-9]+)":',table,re.M)
    sentences=work/'sentences.rs'
    write(sentences,table+'\nconst CODES: &[&str] = &'+json.dumps(tags)+';\n')
    os.environ['STORE_SENTENCES']=str(sentences)
    run('cargo','rustc',*cargo,'--release','--bin','generated','--',
        '-L','native='+str(work),'-l','static=gs',cwd=work/'oracle')
    result=run(work/'harvest-target/release/generated')
    seed,total,messages,receipts,locations,notices=map(int,result.strip().split(','))
    assert notices==total==1_000_000 and 0<messages<receipts<total and 0<locations<total
    return dict(seed=seed,per_entry=total,messages=messages,receipts=receipts,locations=locations,notices=notices)


def check():
    report['removed_calls_rejected']=overlay['preflight'](rust,work)
    print('Removed calls refused',len(report['removed_calls_rejected']),flush=True)
    driver.phase='oracle'
    report['rustc']=run('rustc','--version').strip()
    report['base_snapshots']=verify_snapshots()
    raw=harvest()
    print('Stock observations',len(raw.splitlines()),flush=True)
    driver.phase='rung1'
    code=build()
    report['rung1']={t:verify(work/'native/store.lsrk',t) for t in ['native64','wasm32']}
    report['source_sha256']=digest(code)
    print('Lean',report['rung1'],flush=True)
    driver.phase='rung2'
    report['rung2']=portable(code,raw)
    report['rung2']['generated']=generated()
    print('Replay',report['rung2'],flush=True)
    report['owner']=check_owner('holds',work,run,verify,digest)
    runpy.run_path(str(here/'slot_check.py'))['check'](work,run)
    report['owner']['slot_projection']='passed'
    report['boundaries']=runpy.run_path(str(here/'review/boundaries.py'))['check'](work,driver)
    print('Lending and release',report['boundaries'],flush=True)
    print('Owner',report['owner'],flush=True)
    driver.phase='rung3'
    report['rung3']=overlay['compare'](rust,work,target,run)
    rows=list(csv.DictReader((root/'coverage.csv').open()))
    group=next(r for r in csv.DictReader(Path('GROUPS.tsv').open(),delimiter='\t') if r['group']=='holds')
    assigned=group['paths'].split(',')
    assert sorted(r['rust_path'] for r in rows)==sorted(assigned)
    for ledger in Path('.').rglob('coverage.csv'):
        if ledger!=root/'coverage.csv':
            with ledger.open() as table:
                assert not set(assigned).intersection(r['rust_path'] for r in csv.DictReader(table)),ledger
    for row in rows:
        assert int(row['rust_lines'])==len((rust/row['rust_path']).read_bytes().split(b'\n'))
        assert all(Path(name).is_file() for name in row['k_paths'].split())
        if row['kind']=='test':
            suite=row['rust_path'].split('/')[3].split('.')[0]
            assert report['rung3']['assigned'][suite]
    report['coverage']=coverage([dict(row,ledger='holds/coverage.csv') for row in rows])
    print(report['coverage'])


if __name__=='__main__':
    if mode=='lending':
        runpy.run_path(str(here/'review/reference.py'))['compare'](rust,work,driver)
        sys.exit(0)
    if mode=='join':
        # Both the native join and the K replay stage a separate client.
        import groups, records
        groups.stage=records.stage=stage
        runpy.run_path(str(here/'join.py'))['check'](driver,work)
        sys.exit(0)
    if mode=='delivery':
        runpy.run_path(str(here/'delivery/check.py'))['check'](rust,work,driver,package,test,sys.argv[2:]==['record'])
        sys.exit(0)
    if mode=='audit':
        runpy.run_path(str(here/'sweep.py'))['audit'](work)
        sys.exit(0)
    if mode=='bench':
        runpy.run_path(str(here/'bench.py'))['bench'](rust,work,run,build,package,overlay,driver)
        sys.exit(0)
    try:
        check()
    except Exception as error:
        report['failures'].append(str(error))
        raise
    finally:
        report['commands']=driver.steps
        write(work/'latest.json',json.dumps(report,indent=2)+'\n')
    write(root/'evidence.json',(work/'latest.json').read_text())
