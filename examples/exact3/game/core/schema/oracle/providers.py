"""Build schema bodies with the lead's published sibling modules."""
from hashlib import sha256
from pathlib import Path
import json
import os
import subprocess
import sys


def imports(root, name, modules, provider):
    core = root.parent
    here = root/'oracle'
    laser = os.environ['LASER']
    work = Path.cwd()/('import-'+name)
    work.mkdir()
    if provider:
        subprocess.run([sys.executable, core/'oracle/base'/provider, core], cwd=work, check=True)
    for module in modules:
        (work/module).write_bytes((core/'shared'/module).read_bytes())
    if name == 'catalog':
        # The generated codec exports GDReader. Use the lead's private
        # symbol projection so shapes can share that sibling namespace.
        import runpy
        symbols = runpy.run_path(str(core/'oracle/shared.py'))
        shape = work/'shapes.lsrk'
        shape.write_text(symbols['data_module'](shape,shape.read_text()))
    dependencies = {p.name:sha256(p.read_bytes()).hexdigest() for p in work.glob('*.lsrk')}
    entry = name+'.lsrk'
    tests = (here/(name+'_test.lsrk')).read_text()
    (work/entry).write_text((here/(name+'_import.txt')).read_text()+(root/entry).read_text()+tests)
    out = subprocess.check_output([laser,'test',entry,'--target=native64','--json'],cwd=work,text=True)
    (work/'test.json').write_text(out)
    report = json.loads(out)
    assert report['ok'] and report['passed']==tests.count('pub fn test_gc_')>0
    assert len(report['entries'])==1 and report['entries'][0]['status']=='complete'
    subprocess.run([laser,'build',entry,'--target=wasm32','--release','-o',name+'.wasm'],
                   cwd=work,check=True)
    return dict(native=report['passed'], wasm_build=True, sha256=dependencies)


def compare_games(root, rust, game):
    work = Path.cwd()
    subprocess.run([sys.executable,root.parent/'oracle/base/calls_fixture.py'],check=True)
    (work/'registration.rs').write_bytes((root/'oracle/adapter/games.rs').read_bytes())
    env = dict(os.environ, CARGO_PKG_NAME='exact-game-core', SCHEMA_ABI=str(work/'abi/schema.rs'))
    for mode in ('stock','closed'):
        flags = [] if mode=='stock' else ['--cfg','schema_closed','-Lnative='+str(work),'-lstatic=schema']
        subprocess.run([*rust,*flags,work/'registration.rs','-o',work/('games-'+mode)],cwd=game,env=env,check=True)
    def observe(mode, **control):
        out = subprocess.check_output([work/('games-'+mode)],env=dict(env,**control),text=True)
        (work/('games-'+next(iter(control),mode)+'.log')).write_text(out)
        return out
    stock = observe('stock')
    assert observe('closed')==stock
    count = sum(s.startswith('game ') for s in stock.splitlines())
    assert count==4
    for control in ('SKIP_BIND','ALTER_BIND'):
        changed = observe('closed',**{control:'1'})
        assert changed!=stock and not set(stock.splitlines()).intersection(
            row for row in changed.splitlines() if row.startswith('game '))
    assert observe("closed",DISCARD_BIND="1",ALTER_BIND="1")==stock
    return dict(games=count, discard_refused=True, skip_refused=True, alteration_refused=True, sha256=sha256(stock.encode()).hexdigest())


def sessions(root, rust, game):
    work = Path.cwd()
    for name in ('capwire', 'boundary'):
        subprocess.run([sys.executable, root.parent/'oracle/base'/(name+'_fixture.py')],check=True)
    (work/'sessions.rs').write_bytes((root/'oracle/adapter/sessions.rs').read_bytes())
    env = dict(os.environ, CARGO_PKG_NAME='exact-game-core', SCHEMA_ABI=str(work/'abi/schema.rs'))
    command = work/'sessions'
    subprocess.run([*rust,'-O','-Lnative='+str(work),'-lstatic=schema',work/'sessions.rs','-o',command],
                   cwd=game,env=env,check=True)
    for mode in ('skip','alter','discard'):
        trial = subprocess.run([command,mode],capture_output=True,text=True)
        Path('sessions-'+mode+'.log').write_text(trial.stderr)
        assert (trial.returncode==0)==(mode=='discard')
        assert ('changed first' in trial.stderr)==(mode!='skip')
        if mode!='discard':
            assert 'assertion' in trial.stderr
    counts = json.loads(subprocess.check_output([command],text=True))
    assert len(counts)==3 and min(counts)>0 and sum(counts)==1_000_000
    return dict(ok=counts[0],end=counts[1],trailing=counts[2],hook_runs=10,
                skip_refused=True, alteration_refused=True, discard_refused=True)


def declarations(root, rust, game):
    work = Path.cwd()
    source = work/'projection'
    source.mkdir()
    tests = source/'declarations.rs'
    tests.write_bytes((game/'core/tests/declarations.rs').read_bytes()+(root/'oracle/adapter/retained.rs').read_bytes())
    env = dict(os.environ, CARGO_PKG_NAME='exact-game-core', SCHEMA_ABI=str(work/'abi/schema.rs'))
    command = source/'tests'
    subprocess.run([*rust,'--test','-Lnative='+str(work),'-lstatic=schema',tests,'-o',command],
                   cwd=game,env=env,check=True)
    for name in ('retained_paths','nested_capacities'):
        for mode in ('normal','skip','alter','discard'):
            trial = subprocess.run([command,'--nocapture','--exact','schema_projection::'+name],
                env=dict(env,PROJECTION_CONTROL=mode),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (source/(name+'-'+mode+'.log')).write_text(trial.stdout)
            assert ('altered ' in trial.stdout)==(mode in ('alter','discard')),trial.stdout
            assert ('1 passed' in trial.stdout and trial.returncode==0) if mode in ('normal','discard') else (
                '1 failed' in trial.stdout and 'assertion' in trial.stdout and trial.returncode),trial.stdout
    for mode in ('normal','skip','alter','discard'):
        trial = subprocess.run([command,'--nocapture','--exact','schema_projection::retained_paths'],
            env=dict(env,CAPTURE_CONTROL=mode,PROJECTION_CONTROL='normal'),
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        (source/('capture-'+mode+'.log')).write_text(trial.stdout)
        assert ('altered capture' in trial.stdout)==(mode in ('alter','discard')),trial.stdout
        if mode in ('normal','discard'):
            assert trial.returncode==0 and '1 passed' in trial.stdout,trial.stdout
            captures=trial.stdout.count('verified capture')
            assert captures==4
        else:
            assert trial.returncode and 'assertion' in trial.stdout and '1 failed' in trial.stdout,trial.stdout
    return dict(pairs=8,metadata=12,captures=captures,skip_refused=3,alteration_refused=3,discard_refused=3)


def paired(root):
    """Report the path projection separately from full reader errors."""
    work = Path.cwd()
    game = Path(os.environ["RUST_TREE"])/"game"
    libs = [Path(f) for line in Path("cargo.log").read_text().splitlines() if line.startswith("{")
            for f in json.loads(line).get("filenames", [])]
    core = next(p for p in libs if p.name == "libexact_game_core.rlib")
    args = ["rustc", "--edition=2021", "-O", "--extern", f"exact_game_core={core}"]
    args.extend("-Ldependency="+str(p) for p in {p.parent for p in libs})
    args.extend(["-Lnative="+str(work), "-lstatic=schema", root/"oracle/paired.rs", "-o", work/"paired"])
    env = dict(os.environ, SCHEMA_ABI=str(work/"abi/schema.rs"), CARGO_PKG_NAME="exact-game-core")
    subprocess.run(args,cwd=game,env=env,check=True)
    counts = json.loads(subprocess.check_output([work/"paired"],text=True))
    assert len(counts)==3 and min(counts)>0 and sum(counts)==1_000_000
    return dict(different=counts[0],equal=counts[1],malformed=counts[2])


def catalog(root, rust, game):
    work = Path.cwd()
    source = work/'catalog-fixture'
    source.mkdir()
    subprocess.run([sys.executable, root.parent/'oracle/base/resourceinfo_fixture.py'], cwd=source,check=True)
    (source/'main.rs').write_bytes((root/'oracle/catalog.rs').read_bytes())
    binary=source/'compare'
    subprocess.run([*rust,'-Lnative='+str(work),'-lstatic=schema',source/'main.rs','-o',binary],
                   cwd=game,env=dict(os.environ,CARGO_PKG_NAME='exact-game-core'),check=True)
    for mode in ('normal','info','decode'):
        run=subprocess.run([binary],env=dict(os.environ,CATALOG_CONTROL=mode),text=True,
                           stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (source/(mode+'.log')).write_text(run.stdout)
        if mode=='normal':
            assert not run.returncode,run.stdout[-800:]
            counts=[run.stdout.count('checked '+str(i)+' ') for i in range(1,4)]
            assert counts==[38,22,8],counts
        else:
            assert run.returncode and 'assertion' in run.stdout,run.stdout
    return dict(table=counts[0],blob=counts[1],seen=counts[2],altered_refused=2)


def paged(root, rust, game):
    work = Path.cwd()
    subprocess.run([sys.executable, root.parent/'oracle/base/pagehash_fixture.py'], check=True)
    (work/'paged.rs').write_bytes((root/'oracle/adapter/paged.rs').read_bytes())
    env = dict(os.environ, CARGO_PKG_NAME='exact-game-core', SCHEMA_ABI=str(work/'abi/schema.rs'))
    command = work/'paged'
    subprocess.run([*rust, '-O', '-Lnative='+str(work), '-lstatic=schema',
                    work/'paged.rs', '-o', command], cwd=game, env=env, check=True)
    counts = json.loads(subprocess.check_output([command],text=True))
    assert len(counts)==4 and min(counts)>0
    for mode in ('skip','alter'):
        trial = subprocess.run([command,mode],capture_output=True,text=True)
        Path('paged-'+mode+'.log').write_text(trial.stderr)
        assert trial.returncode and 'body 1 pass 0' in trial.stderr
    return dict(zip(('map','vector','scalar','nested'), counts), skip_refused=True, alteration_refused=True)
