import json, os, re, shutil, sys
from pathlib import Path
sys.path.insert(0, str(Path.cwd().parent/'oracle'))
from group_runner import (evidence, finish, laser, oracle, repo,
                          run, rust, rustc, work, wasm_replay)
from fast import sweep

def replay(module, program):
    path = module+'_test.lsrk'
    (work/path).write_text(program)
    report=json.loads(run(2,'replay_'+module,[laser,'test',path,'--json']))
    assert report['ok'] and report['passed']==program.count('pub fn test_cli_')>0
    assert [(e['path'],e['status']) for e in report['entries']]==[(path,'complete')]
    evidence['rungs']['2'][-1].update(passed=report['passed'],arms=['native','sanitizers','Pilot'])
    wasm_replay(module+'_wasm',(module,))

def build(module):
    path=module+'.lsrk'
    shutil.copyfile(repo/path,work/path)
    run(1,'verify_'+module,[laser,'verify',path,'--lean'])
    log=run(1,'build_'+module,[laser,'build',path,'--release','--lean','--emit-abi','abi',
                                '--static-lib','lib'+module+'.a'])
    assert evidence['compiler_pin'][:12] in (work/'abi'/(module+'.rs')).read_text().splitlines()[0]
    sites=re.search(r'(\d+)/(\d+) CheckIr sites approved',log)
    if not sites:
        assert 'approved' in evidence['rungs']['1'][-1]
        return
    evidence['rungs']['1'][-1].update(approved=int(sites[1]),residual=int(sites[2])-int(sites[1]))

def vectors(name, data):
    path=oracle/(name+'.tsv')
    if os.getenv('CAPTURE_SNAPSHOT')=='1':
        path.write_text(data)
    assert data and data==path.read_text(), 'Rust answers changed for '+name
    evidence['rungs']['2'][-1]['vectors']=len(data.splitlines())

def admission():
    shutil.copyfile(oracle/'admission.rs',work/'admission.rs')
    rustc('admission','answers','-L','native=.','-l','static=admission',deps=('exact_kernel_style',))
    if sys.argv[1:]==['bench']:
        data=run(2,'bench',['./answers','bench'])
        print(data,end='')
        (repo/'bench.tsv').write_text(data)
        return
    data=run(2,'schema',['./answers'])
    vectors('admission',data)
    body='from "admission.lsrk" import cli_snapshot_admits, cli_snapshot_admits_prop\n'
    for kind,fn in [('style','cli_snapshot_admits'),('prop','cli_snapshot_admits_prop')]:
        rows={int(i):flag for key,i,name,flag in (r.split('\t') for r in data.splitlines()) if key==kind}
        flags=''.join(rows.get(i,'0') for i in range(max(rows)+2))
        body+=f'''
pub fn test_cli_snapshot_{kind}() -> bool:
 let expected=b"{flags}"
 for i in 0..<expected.len:
  if {fn}(i)!=(expected[i]==49): return false
 return not {fn}(4294967295)
'''.replace('\n  ','\n\t\t').replace('\n ','\n\t')
    replay('admission',body)

def main():
    evidence['rustc_version']=run(2,'version',['rustc','--version'],cwd=rust).strip()
    assert evidence['rustc_version'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract',
                   '--lib','--message-format=json'],cwd=rust)
    build('admission')
    admission()
    if sys.argv[1:]==['bench']: return
    from tree import tree
    build('tree')
    tree(replay,vectors)
    from inline import inline
    build('inline')
    inline(replay,vectors)
    from refresh import refresh
    build('refresh')
    refresh(replay,vectors)
    from entry import entry
    build('entry')
    entry(replay,vectors)
    from payload import payload
    base=repo.parents[2]/'base/snapshot'
    newest=sorted(base.glob('[0-9][0-9][0-9]'))[-1]
    print('base',newest.name)
    evidence['base']=newest.name
    for name in ('text.lsrk','number.lsrk','fields.lsrk','json.lsrk','pull.lsrk','digest.lsrk','codec.lsrk','radix.lsrk'):
        vendor=repo.parent/'vendor/base'/name
        assert vendor.read_bytes()==(newest/name).read_bytes()
        shutil.copyfile(vendor,work/name)
    os.environ.pop('SNAPSHOT_ITERATE',None)
    from source_rules import source_rules
    source_rules(build,replay,vectors)
    from styles import styles
    styles(build,replay,vectors)
    from order import order
    order(build,replay,vectors)
    from paragraph import paragraph
    paragraph(build,replay,vectors)
    from preview import preview
    preview(build,replay,vectors)
    from gradient import gradient
    gradient(build,replay,vectors)
    from named import named
    named(build,replay,vectors)
    from images import images
    build('images')
    images(replay,vectors)
    build('payload')
    payload(replay,vectors)
    from schema import schema
    schema(build,replay,vectors)
    shutil.copyfile(repo.parent/'shared/shared.lsrk',work/'shared.lsrk')
    build('pipeline')
    replay('pipeline',(oracle/'pipeline_test.lsrk').read_text())
    from placements import placements
    build('placements')
    placements(replay,vectors)
    from declarations import declarations,generated_types
    build('declarations')
    declarations(replay,vectors)
    generated_types()
    sweep('styles')
    sweep('order')
    sweep('paragraph')
    sweep('preview')
    sweep('gradient')
    sweep('named')
    sweep('source_rules')
    sweep('declarations')
    sweep('placements')
    sweep('pipeline')
    sweep('activity_schema')
    sweep('payload')
    sweep('admission')
    sweep('tree')
    sweep('entry')
    sweep('refresh')
    sweep('inline')
    sweep('images')
    from suites import suites
    suites(['admission','named','tree','refresh','payload','images','activity_schema','placements','source_rules','declarations','order','paragraph','preview','gradient','styles'])

if sys.argv[1:]==['bench']:
    main()
elif not sys.argv[1:]:
    finish(main)
else:
    sys.exit('usage: ./check.sh [bench]')
