"""Build just one new module for iteration. The full check always uses 10**6."""
import json
import shutil
import sys
from group_runner import evidence, laser, oracle, repo, run, rust, work, wasm_replay

sections = dict(media='sources.rs', bindings='sources/data.rs', tables='sources/tail.rs', ledger='sources/static_data.rs', redact='sources/load.rs')
size = 1_000_000


def stage(name):
    src = (rust / 'contract/cli/src' / sections[name]).read_text()
    if name == 'media':
        src = src[src.index('        let faces = |font:'):src.index('        macro_rules! all')]+'(fonts,sounds)'
    if name == 'bindings':
        src = src[src.index('        if name.starts_with("local/") {',src.index('fn load_package(')):src.index('\n    }',src.index('        let all = imported.is_some_and'))]
    if name == 'tables':
        pred=src.split('.filter(|p| ',1)[1].split('\n',1)[0][:-1]
        assert 'tables.sort();' in src
        src=('paths.retain(|(_,p)| '+pred+');\npaths.sort_by(|a,b|a.1.cmp(&b.1));'
             'paths.into_iter().map(|(i,_)|i).collect()')
    if name == 'ledger':
        assert 'cache.get(&key)' in src and 'cache.insert(key, loaded.clone())' in src
        src=('if let Some(&id)=cache.get(&key) {id} else if insert {'
             'let id=cache.len() as i64+1; cache.insert(key,id); id} else {0}')
    if name == 'redact':
        src=next(line for line in src.splitlines() if line.strip().startswith('message.replace('))
    (work/(name+'_pin.in')).write_text('{\n'+src+'\n}\n')
    shutil.copyfile(oracle/(name+'_tests.lsrk'),work/(name+'_test.lsrk'))
    shutil.copyfile(oracle/(name+'_oracle.rs'),work/(name+'_oracle.rs'))


def compare(name, count):
    stage(name)
    run(2,'compile_'+name+'_oracle',['rustc','--edition=2024','-O',name+'_oracle.rs',
        '-L','native=.','-l','static='+name,'-o',name+'_oracle'])
    results = json.loads(run(2,name+'_oracle',['./'+name+'_oracle',str(count)]))
    assert results and all(n==count for n in results.values())
    evidence['rungs']['2'][-1]['comparisons'] = results


def iterate(name, count):
    from audit import section_sample
    from group_runner import failures
    evidence["rustc"]=run(2,"rustc",["rustc","--version"]).strip()
    for entry in dict.fromkeys(['media',name]):
        shutil.copyfile(repo/(entry+'.lsrk'),work/(entry+'.lsrk'))
    run(1,'verify_'+name,[laser,'verify',name+'.lsrk','--lean'])
    run(1,'build_'+name,[laser,'build',name+'.lsrk','--release','--lean',
                         '--static-lib','lib'+name+'.a','--emit-abi','abi'])
    compare(name,count)
    print(run(2,'direct_'+name,[laser,'test',name+'_test.lsrk']))
    wasm_replay('graph_'+name,[name])
    if 'sweep' in sys.argv:
        section_sample(name)
        assert not failures, failures


if __name__=='__main__':
    iterate(sys.argv[1],4096)
