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
    build('cells')
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract',
                   '--lib','--message-format=json'],cwd=rust)
    src=(rust/'contract/cli/src/gallery.rs').read_text()
    unit=src.split('let got = cells(&',1)[1].split(');',1)[0]
    (work/'unit.in').write_text('vec!'+unit)
    shutil.copyfile(oracle/'adapter/cells.rs', work/'adapter.rs')
    shutil.copyfile(oracle/'cells.rs', work/'cell_cases.rs')
    rustc('cell_cases','cell_cases','-Lnative=.','-lstatic=cells')
    if sys.argv[1:]==['bench']:
        print(run(2,'bench',['./cell_cases','bench']))
        return
    rows=run(2,'cells',['./cell_cases'])
    transcript('cells',rows)
    replay('cells',cell_tests(rows))
    audit('cells')


if sys.argv[1:]==['bench']:
    main()
else:
    finish(main)
