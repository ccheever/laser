"""Native group. Keep oracle acquisition separate from K-only replay."""
import json
import os
from pathlib import Path
import re
import shutil
import statistics
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import run, repo, work, rust, oracle, evidence, laser, finish, wasm_replay

def literal(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in [34,92] else f'\\x{b:02x}' for b in s.encode())+'"'

def link(name,libs,label=None):
    args=['--edition=2024','-O',name+'.rs','-o',name,'-Lnative=.']
    files={}
    parents=set()
    for line in (work/'cargo.log').read_text().splitlines():
        if not line.startswith('{'): continue
        msg=json.loads(line)
        if msg.get('reason')!='compiler-artifact': continue
        for path in msg['filenames']:
            if path.endswith(('.rlib','.so','.dylib')):
                parents.add(Path(path).parent)
                if msg['target']['name'] in ('contract','contract_syntax','contract_types') or msg['profile']['opt_level']=='3':
                    files[msg['target']['name']]=Path(path)
    for dep in ['contract','serde_json']+(['contract_syntax','contract_types'] if name=='windows' else []):
        args+=['--extern',dep+'='+str(files[dep])]
    for parent in sorted(parents):
        args+=['-L','dependency='+str(parent)]
    (work/(name+'.args')).write_text('\n'.join(args+['-lstatic='+lib for lib in libs])+'\n')
    run(2,'link_'+(label or name),['rustc','@'+name+'.args'])

def build(module):
    run(1,'verify_'+module,[laser,'verify',module+'.lsrk','--lean'])
    run(1,'build_'+module,[laser,'build',module+'.lsrk','--release','--lean',
        '--emit-abi','abi','--static-lib','lib'+module+'.a'])

def replay(module,source):
    path=module+'_test.lsrk'
    (work/path).write_text(source)
    report=json.loads(run(2,'replay_'+module,[laser,'test',path,'--json']))
    assert report['ok'] and report['passed']==source.count('pub fn test_cli_')>0
    assert len(report['entries'])==1 and report['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1].update(passed=report['passed'])
    wasm_replay(module+'_wasm',(module,))

def platform(data):
    src='from "platform.lsrk" import cli_native_mask\n'
    for i,line in enumerate(data.splitlines()):
        mask,name,result=line.split('\t')
        src+=f'pub fn test_cli_platform_{i}() -> bool:\n\treturn cli_native_mask(mask: {mask}, name: {literal(name)})=={result}\n'
    replay('platform',src)

def joined(text,wire):
    from stage import typed,words
    parts=words(text,literal).splitlines()+typed(wire,literal).splitlines()
    return '\n'.join([s for s in parts if s.startswith('from ')]+[s for s in parts if not s.startswith('from ')])+'\n'

def controls():
    from adapter.install import controls as create, ENTRIES
    probe=(oracle/'bypass.rs').read_text()
    create(work,rust,probe)
    link('bypass',['words','walk'])
    run(2,'transmission',['./bypass'])
    for action in ('skip','discard'):
        for name in ENTRIES:
            label=action+'_'+name
            create(work,rust,probe,**{action:name})
            link('bypass',['words','walk'],label)
            assert run(2,label,['./bypass'],exits=(7,)).strip()=='bypassed '+name
            evidence['rungs']['2'][-1].update(rejected=True,entry=name,action=action)
    steps=[step for step in evidence['rungs']['2'] if step.get('rejected')]
    assert len(steps)==len(ENTRIES)*2
    evidence['adapter_controls']=dict(entries=len(ENTRIES),refused=len(steps))

def main():
    evidence['rustc_version']=run(1,'rustc',['rustc','--version'],cwd=rust).strip()
    assert evidence['rustc_version'].split()[1]==re.search('channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    assert 'git='+evidence['compiler_pin'] in run(1,'compiler',[laser,'--version'])
    for path in [*repo.glob('*.lsrk'),*oracle.glob('*.rs')]:
        shutil.copyfile(path,work/path.name)
    from stage import stage
    stage(repo,work)
    shutil.copytree(oracle/'adapter',work/'adapter',dirs_exist_ok=True)
    lines=run(1,'base_snapshot',['python3',oracle/'snapshot.py']).splitlines()
    assert lines
    evidence['rungs']['1'][-1].update(matches=lines)
    print(lines[-1])
    build('platform')
    run(2,'cargo',['cargo','build','--offline','--locked','-p','contract','--lib','--target-dir',work/'reference-target','--message-format=json'],cwd=rust)
    if sys.argv[1:]==['sections']:
        from sections import measure
        return measure(build,link)
    if sys.argv[1:]==['bench']:
        link('bench',['platform'])
        samples=run(2,'bench',['./bench'])
        print('platform lookup ns per 220000 calls. Rust, repeat, K\n'+samples)
        rows=[list(map(int,s.split())) for s in samples.splitlines()]
        for j in (1,2):
            print(statistics.quantiles([r[j]/r[0] for r in rows],n=4))
        return
    link('reference',[])
    text=run(2,'vectors',['./reference'])
    assert text and text==(oracle/'platform.tsv').read_text()
    platform(text)
    run(1,'verify_values',[laser,'verify','values.lsrk','--lean'])
    build('words')
    build('walk')
    controls()
    link('words',['words'])
    text=run(2,'words_cases',['./words'])
    assert text and text==(oracle/'words.tsv').read_text()
    wire=run(2,'typed_cases',['./words','typed'])
    assert wire and wire==(oracle/'values.tsv').read_text()
    replay('words',joined(text,wire))

    n=int(run(2,'generated',['./words','sweep']))
    assert n>=5000000
    evidence['rungs']['2'][-1].update(comparisons=n,seed=427)
    from stage import packages, slot, windows, window_source, commands, command_source, source, writers
    for name,generate in [('slot',slot),('packages',packages),('source',source),('commands',commands),('windows',windows)]:
        if name=='windows':
            window_source(repo,work)
        elif name=='commands':
            command_source(repo,work)
        else:
            if name=='source': writers(repo,work)
            build(name)
        link(name,[])
        output=run(2,name+'_cases',['./'+name])
        text=''.join(line for line in output.splitlines(True) if line.startswith('['))
        assert text and text==(oracle/(name+'.tsv')).read_text()
        replay(name,generate(text,literal))
    from walk import stage_walk,walk_cases
    stage_walk()
    link('walk',['walk'])
    text=run(2,'walk_cases',['./walk'])
    assert text and text==(oracle/'walk.tsv').read_text()
    replay('walk',walk_cases(text,literal))
    count=int(run(2,'generated_walk',['./walk','1000000']))
    assert count>=1000000
    evidence['rungs']['2'][-1].update(comparisons=count,seed=731)
    from audits import sweep
    sweep("platform")
    sweep("words")
    sweep("values")
    sweep("walk")
    sweep("slot")
    sweep("packages")
    sweep("source")
    if sys.argv[1:]!=['--group']:
        from integration import suites
        suites()

if __name__=='__main__':
    if sys.argv[1:] in (['bench'],['sections']): main()
    else: finish(main)
