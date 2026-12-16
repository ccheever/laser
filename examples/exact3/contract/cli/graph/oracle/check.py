from pathlib import Path
import json
import os
import re
import shutil
import sys

sys.path.insert(0, str(Path.cwd().parent/'oracle'))
from group_runner import (audit, evidence, finish, laser, oracle, repo, run,
                          rust, rustc, wasm_replay, work)

modules = ['sources','static_data']
cli = rust/'contract/cli'


def capture():
    dataset = (cli/'tests/it/dataset.rs').read_text()
    snippets = re.findall(r'App::new\(\s*"\w+",\s*(r#".*?"#|"")\s*,', dataset)
    assert len(snippets) == dataset.count('App::new(')-1
    manifests = ['{"name":"D","app":{"id":"com.example.d","name":"D"}'+s[3:-2]+'}'
                 for s in snippets]
    (work/'dataset.in').write_text('vec!['+','.join(map(json.dumps, manifests))+']')
    shutil.copyfile(oracle/'harvest.rs', work/'harvest.rs')
    rustc('harvest', 'harvest', deps=['serde_json'])
    rows = run(2, 'harvest', ['./harvest'])
    vectors = oracle/'beside.tsv'
    if 'record' in sys.argv:
        vectors.write_text(rows)
    assert rows == vectors.read_text()
    evidence['rungs']['2'][-1].update(vectors=len(rows.splitlines()), manifests=len(snippets))
    lines = ['from "sources.lsrk" import cli_code_beside, cli_design_path, cli_design_path_in',
             'pub fn test_cli_graph_beside() -> bool:']
    for row in rows.splitlines():
        ts, cargo, m, h, yes, named, app, exists, design = row.split()
        lines += [f'\tif cli_code_beside(ts: {ts}, cargo: {cargo}, modules: {m}, hatches: {h})!={yes}: return false',
                  f'\tif cli_design_path(parent: true, named: {named}, app: {app}, exists: {exists}, beside: 12)!={design}: return false']
    lines += ['\tif cli_design_path(parent: false, named: 1, app: true, exists: true, beside: 2)!=4294967295: return false',
              '\treturn cli_design_path_in(parent: true, named: 4294967295, app: true, exists: false, overlay: true, beside: 2)==2']
    (work/'sources_test.lsrk').write_text('\n'.join(lines)+'\n')


def main():
    from audit import checked_sample
    evidence['rustc'] = run(2,'rustc',['rustc','--version']).strip()
    assert evidence['rustc'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    assert 'git='+evidence['compiler_pin'] in run(1,'compiler',[laser,'--version'])
    run(2,'cargo',['cargo','build','--release','--offline','--locked','-p','contract',
                   '--lib','--message-format=json'],cwd=rust)
    shutil.copyfile(repo.parent/'shared.lsrk',work/'shared.lsrk')
    run(1,'snapshot',['python3',repo.parent/'oracle/snapshot.py'])
    for mod in ['source_table','source_graph']:
        shutil.copyfile(repo.parent/'shared'/(mod+'.lsrk'),work/(mod+'.lsrk'))
    for mod in ['text','digest','codec']:
        shutil.copyfile(repo.parent/'vendor/base'/(mod+'.lsrk'),work/(mod+'.lsrk'))
    for module in modules:
        name = module+'.lsrk'
        shutil.copyfile(repo/name, work/name)
        run(1,'verify_'+module,[laser,'verify',name,'--lean'])
        run(1,'build_'+module,[laser,'build',name,'--lean','--release',
                               '--static-lib','lib'+module+'.a','--emit-abi','abi'])
    capture()
    if 'bench' in sys.argv:
        shutil.copyfile(oracle/'bench.rs',work/'bench.rs')
        rustc('bench','bench','-L','native=.','-l','static=sources')
        samples = run(2,'bench',['./bench'])
        from static_check import generate
        generate()
        paths = run(2,'bench_specs',['./generate','bench'])
        (oracle/'spec_bench.csv').write_text(paths)
        print(samples, paths)
        (oracle/'bench.csv').write_text(samples)
        return
    from static_check import static
    static()
    entries = [m+'_test.lsrk' for m in modules]
    report = json.loads(run(2,'native',[laser,'test',*entries,'--json']))
    assert report['ok'] and report['passed'] and all(e['status']=='complete' for e in report['entries'])
    assert [Path(e['path']).name for e in report['entries']]==entries
    evidence['rungs']['2'][-1].update(passed=report['passed'], failed=report['failed'])
    wasm_replay('graph_join',modules)
    for module in modules:
        checked_sample(module)


if 'bench' in sys.argv:
    main()
else:
    finish(main)
