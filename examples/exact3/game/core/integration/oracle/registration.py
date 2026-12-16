"""Capture registered.mjs's cases without replacing Bun in the Rust suite."""
from pathlib import Path
import json
import re
import subprocess
from replay import literal


def capture(game, log, work):
    root = game/'core'
    js = (game/'render-core/tests/suite/registered.mjs').read_text()
    start = js.index('function sources(')
    body = js[start:js.index('const suiteRows = listing',start)]
    body += js[js.index('const check = (f = files'):]
    # Use the original listing, missing(), filesystem fixture and all assertions.
    # Cargo's log gives the exact already built executables in both layouts.
    programs = {}
    for program,path in re.findall(r'^\s+Running (.+?) \((.+)\)$',log.read_text(),re.M):
        if 'exact_game_drift-' in path: break
        name = 'library' if program.startswith('unittests') else Path(program).stem
        programs[name] = str((game/path).resolve())
    manifest = (root/'Cargo.toml').read_text()
    targets = re.findall(r'\[\[test\]\]\s*name = "(\w+)"\s*path = "tests/([^"]+)"',manifest)
    assert set(programs)=={'library',*(n for n,f in targets)}, programs
    setup = js[js.index('import assert'):js.index('const manifest =')]
    setup += js[js.index('function listing'):js.index('// A dependency directory')]
    setup += '''
const manifest={package:{name:'exact-game-core'}};
const programs=JSON.parse(process.argv[2]), roots=JSON.parse(process.argv[3]);
const suiteRows=listing(programs.suite), libraryRows=listing(programs.library);
const targets=roots.filter(([n])=>n!=='suite').map(([name,file])=>({name,file,rows:listing(programs[name])}));
'''
    body = body.replace('return [...bad].sort();','''
    const declarations = Array.from(source.matchAll(/^#\\[path = "([^"]+)"\\]\\s*mod (\\w+);/gm),
        ([_,path,name])=>[name,relative(tests,realpathSync(join(tests,path)))]);
    console.log(JSON.stringify({files:[...files],declarations,libraryRows,suiteRows,targets,bad:[...bad].sort()}));
    return [...bad].sort();''')
    script=work/'capture.mjs'
    script.write_text(setup+body)
    raw=subprocess.check_output(['node',script,json.dumps(programs),json.dumps(targets)],cwd=root,text=True)
    (work/'registration.jsonl').write_text(raw)
    return [json.loads(line) for line in raw.splitlines()]


def pack(case):
    # Transport names and distinct source locations as interned handles.
    files,modules,locations={},{},{}
    def file(path):
        return files.setdefault(path,len(files)+1)
    def module(name):
        return modules.setdefault(name,len(modules)+1)
    rows=bytearray()
    def add(*row):
        assert len(row)==6
        rows.extend(row)
    for path,has in sorted(case['files']):
        add(1,file(path),int(has),int('/' not in path),int(path=='lending.rs'),0)
    for r in case['libraryRows']:
        add(2,file(r['file']),0,0,0,0)
    for name,path in case['declarations']:
        add(3,file(path),module(name),file(name+'.rs'),file(name+'/main.rs'),0)
    suite=dict(name='suite',file='suite.rs',rows=case['suiteRows'])
    for index,target in enumerate([suite,*case['targets']],1):
        add(4,file(target['file']),index,int(target['name']=='miri'),0,0)
        for r in target['rows']:
            name,mode,*_ = r['name'].split('::')+['']
            rig=index==1 and name in ('rig','rig_fixes') and r['file']==f'rig/{name}.rs'
            instance=mode if rig and mode in ('taped','untaped') else ''
            key=(r['file'],tuple(r.get('location',[])),instance)
            loc=locations.setdefault(key,len(locations)+1)
            add(5,file(r['file']),module(name),file(name+'.rs'),loc&255,loc>>8)
        add(6,0,0,0,0,0)
    assert len(locations)<2048 and len(files)<256
    bad=bytearray(len(files)+1)
    for path in case['bad']:
        bad[files[path]]=1
    return rows,bad


def generate(cases):
    yield Path('oracle/registered.lsrk').read_text()
    for i,case in enumerate(cases):
        rows,bad=pack(case)
        yield f'pub fn test_gc_integration_registry_{i}() -> bool:\n\treturn gc_integration_registered(rows: {literal(rows)}, expected: {literal(bad)})\n'
