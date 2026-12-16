import json
import os
from pathlib import Path
import re
import shutil
import sys

sys.path.insert(0, str(Path.cwd().parent/'oracle'))
from group_runner import (repo, work, oracle, rust, run, evidence, failures,
                          laser, rustc, wasm_replay, audit, finish, target)


def build(module):
    file = module+'.lsrk'
    shutil.copyfile(repo/file, work/file)
    run(1, 'verify_'+module, [laser,'verify',file,'--lean'])
    run(1, 'build_'+module, [laser,'build',file,'--release','--lean',
                             '--emit-abi','abi','--static-lib','lib'+module+'.a'])


def replay(module, program):
    file = module+'_test.lsrk'
    (work/file).write_text(program)
    run(2, 'replay_'+module, [laser,'test',file])
    assert evidence['rungs']['2'][-1]['passed'] == program.count('pub fn test_cli_') > 0
    wasm_replay(module+'_wasm', [module])


def transcript(name, text):
    expected = oracle/(name+'.tsv')
    assert text and text==expected.read_text(), 'Rust answers changed for '+name
    evidence['rungs']['2'][-1]['vectors']=len(text.splitlines())


def cell_tests(rows):
    code='from "cells.lsrk" import cli_cells, cli_cells_capacity\n'
    for i,line in enumerate(rows.splitlines()):
        data,want=map(json.loads,line.split('\t'))
        code+=f'''
pub fn test_cli_cells_{i}() -> bool:
    var data: FixedArray[u32, {max(1,len(data))}]=fixed_new()
    var dst: FixedArray[u32, {len(want)}]=fixed_new()
'''
        for j,value in enumerate(data):
            code+=f'    data[{j}]={value}\n'
        code+=f'''    let v=data.as_slice().take({len(data)})
    dst[0]=91
    if cli_cells(data: v, edit dst: dst.as_mut_slice().take_mut({len(want)-1}))!=-1: return false
    if dst[0]!=91: return false
    if cli_cells(data: v, edit dst: dst.as_mut_slice())!={len(want)}: return false
'''
        for j,value in enumerate(want):
            code+=f'    if dst[{j}]!={value}: return false\n'
        code+='    return true\n'
    return (code+'''
pub fn test_cli_cells_extent() -> bool:
    if cli_cells_capacity(words: 4294967295, available: 4294967295)!=0: return false
    if cli_cells_capacity(words: 4294967295, available: 4294967294)!=-1: return false
    return cli_cells_capacity(words: 4294967296, available: 4294967295)==-3

pub fn test_cli_cells_invalid() -> bool:
    var data: FixedArray[u32, 2]=fixed_new()
    var dst: FixedArray[u32, 1]=fixed_new()
    data[1]=4294967295
    if cli_cells(data: data.as_slice().take(1), edit dst: dst.as_mut_slice())!=-2: return false
    return cli_cells(data: data.as_slice(), edit dst: dst.as_mut_slice())==-2
''').replace('    ','\t')


def main():
    evidence['rustc_version']=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    import capture, batch
    capture.events(repo,work)
    build('cells')
    build('catalog')
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract',
                   '--lib','--message-format=json'],cwd=rust)
    shutil.copyfile(oracle/'measurement.in',work/'measurement.in')
    src=(rust/'contract/cli/src/gallery.rs').read_text()
    unit=src.split('let got = cells(&',1)[1].split(');',1)[0]
    (work/'unit.in').write_text('vec!'+unit)
    shutil.copyfile(oracle/'adapter/cells.rs', work/'adapter.rs')
    shutil.copyfile(oracle/'cells.rs', work/'cell_cases.rs')
    rustc('cell_cases','cell_cases','-Lnative=.','-lstatic=catalog')
    if sys.argv[1:]==['bench']:
        import capture
        capture.events(repo,work)
        for m in ('inert','handler','actions','bindings','previews','options','inspection'):
            build(m)
        capture.prepare(rust,work,repo)
        capture.preview(rust,work,repo)
        capture.inspection(rust,work,repo)
        rustc('inert_cases','inert_cases','-Lnative=.','-lstatic=handler','-lstatic=inert','-lstatic=actions','-lstatic=bindings',
              deps=('contract_syntax','contract_types','exact_kernel_style','contract_lower'))
        rustc('preview_cases','preview_cases','-Lnative=.','-lstatic=options','-lstatic=previews',deps=('contract_syntax','serde_json'))
        rustc('view_cases','view_cases','-Lnative=.','-lstatic=inspection',deps=('contract_syntax','serde_json','exact_kernel_style'))
        for section in ('cell','inert','preview','view'):
            print(run(2,'bench_'+section,['./'+section+'_cases','bench']))
        from sections import measure
        for mod in ('gallery','placement','generate'):
            build(mod)
            getattr(capture,mod)(rust,work,repo)
        measure()
        return
    rows=run(2,'cells',['./cell_cases'])
    transcript('cells',rows)
    replay('cells',cell_tests(rows))
    raw=run(2,'catalog',['./cell_cases','catalog'])
    cases,seed=raw.rsplit('seed ',1)
    assert seed.split()[:2]==['783','pairs'] and int(seed.split()[2])>=1000000
    evidence['rungs']['2'][-1].update(vectors=len(cases.splitlines()),seeded_pairs=int(seed.split()[2]))
    replay('catalog',batch.catalog(cases)+(oracle/'catalog_test.in').read_text())
    import capture
    import replay as vectors
    from retained import checked_audit
    from integration import suites
    capture.events(repo,work)
    for name in ('inert','handler','actions','bindings','previews','options'):
        build(name)
    capture.prepare(rust,work,repo)
    rustc('inert_cases','inert_cases','-Lnative=.','-lstatic=handler','-lstatic=inert','-lstatic=actions','-lstatic=bindings',
          deps=('contract_syntax','contract_types','exact_kernel_style','contract_lower'))
    lines=run(2,'inert',['./inert_cases']).splitlines(keepends=True)
    seed=[s for s in lines if s.startswith('seed 119 roles ')]
    assert len(seed)==1 and int(seed[0].split()[3])>=1000000
    evidence['rungs']['2'][-1]['seeded_roles']=int(seed[0].split()[3])
    lines.remove(seed[0])
    graph=''.join(s for s in lines if s[0].isdigit())
    actions=''.join(s for s in lines if not s[0].isdigit())
    transcript('inert/graph',graph)
    assert actions==(oracle/'inert/actions.tsv').read_text()
    evidence['rungs']['2'][-1]['role_and_action_cases']=len(actions.splitlines())
    replay('bindings',batch.bindings(graph,actions))
    capture.preview(rust,work,repo)
    rustc('preview_cases','preview_cases','-Lnative=.','-lstatic=options','-lstatic=previews',deps=('contract_syntax','serde_json'))
    options=run(2,'previews',['./preview_cases'])
    options,seed=options.rsplit('seed ',1)
    assert seed.split()[:2]==['1009','options'] and int(seed.split()[2])>=1000000
    evidence['rungs']['2'][-1]['seeded_options_and_filters']=int(seed.split()[2])
    transcript('previews/options',options)
    replay('options',batch.options(options)+(oracle/'options_test.in').read_text())
    for name,program in [('inert',vectors.inert(graph,'inert')),('handler',vectors.inert(graph,'handler')),
                         ('actions',vectors.actions(actions)),('previews',vectors.previews(options))]:
        extra=oracle/(name+'_test.in')
        replay(name,program+(extra.read_text() if extra.exists() else ''))
    build('gallery')
    capture.gallery(rust,work,repo)
    rustc('gallery_cases','gallery_cases','-Lnative=.','-lstatic=gallery')
    generated=run(2,'gallery',['./gallery_cases'])
    rows,seed=generated.rsplit('seed ',1)
    transcript('gallery/text',rows)
    assert seed.split()[:2]==['217','pairs'] and int(seed.split()[2])>=1000000
    evidence['rungs']['2'][-1]['seeded_pairs']=int(seed.split()[2])
    replay('gallery',vectors.gallery(rows))
    build('inspection')
    capture.inspection(rust,work,repo)
    rustc('view_cases','view_cases','-Lnative=.','-lstatic=inspection',deps=('contract_syntax','serde_json','exact_kernel_style'))
    views=run(2,'inspection',['./view_cases'])
    m=re.search(r'^seed 47 frames (\d+)\n',views,re.M)
    assert m and int(m[1])>=1000000
    evidence['rungs']['2'][-1]['seeded_frames']=int(m[1])
    transcript('inspection/frames',views:=views.replace(m[0],''))
    replay('inspection',vectors.inspection(views))
    build('generate')
    capture.generate(rust,work,repo)
    rustc('generate_cases','generate_cases','-Lnative=.','-lstatic=generate')
    traces=run(2,'generate',['./generate_cases'])
    transcript('generate/traces',traces)
    evidence['rungs']['2'][-1]['random']=int(re.search('random (\d+)',traces)[1])
    replay('generate',vectors.generate(traces))
    build('placement')
    capture.placement(rust,work,repo)
    rustc('place_cases','place_cases','-Lnative=.','-lstatic=placement','-lstatic=catalog')
    paths=run(2,'placement',['./place_cases'])
    paths,seed=paths.rsplit('seed ',1)
    assert seed.split()[:2]==['981','paths'] and int(seed.split()[2])>=1000000
    transcript('placement/paths',paths)
    evidence['rungs']['2'][-1]['seeded_paths']=int(seed.split()[2])
    replay('placement',vectors.placement(paths))
    from negative import controls
    controls()
    for name in ('cells','catalog','inert','handler','actions','bindings','previews','options','gallery','inspection','generate','placement'):
        checked_audit(name)
    from joins import run_audits
    run_audits()
    if not sys.argv[1:]:
        suites()
    elif sys.argv[1:]!=['--group']:
        raise ValueError('usage: ./check.sh [bench|--group]')


if sys.argv[1:]==['bench']:
    main()
else:
    finish(main)
