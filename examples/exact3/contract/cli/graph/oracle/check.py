from pathlib import Path
import json
import re
import shutil
import sys

sys.path.insert(0, str(Path.cwd().parent/'oracle'))
from group_runner import (evidence, finish, laser, oracle, repo, run,
                          rust, rustc, wasm_replay, work)

from section import sections, compare as section_compare, size

modules = ['sources','static_data','load','data','walk','tail',*sections]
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
    support=(oracle/'source_tests.lsrk').read_text().splitlines()
    lines[0]+= ', '+support[0].split(' import ')[1]
    lines.extend(support[1:])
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
    for mod in ['source_table','source_graph','diagnostics']:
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
    from observations import hash_bench, digest_tests, data_tests, tail_tests, source_oracles
    if 'bench' in sys.argv:
        from observations import search_bench, walk_bench
        from observations import ownership_bench
        ownership_bench()
        search_bench()
        walk_bench()
        hash_bench()
        shutil.copyfile(oracle/'bench.rs',work/'bench.rs')
        rustc('bench','bench','-L','native=.','-l','static=sources')
        samples = run(2,'bench',['./bench'])
        from static_check import generate
        generate()
        paths = run(2,'bench_specs',['./generate','bench'])
        print(samples, paths)
        return
    from static_check import static
    static()
    source_oracles()
    digest_tests()
    data_tests()
    tail_tests()
    from observations import fixture_tests, boundaries
    fixture_tests()
    boundaries(size)
    for name in sections:
        section_compare(name, size)
    # The walk and tail share one joined test root.
    roots = [m for m in modules if m!='walk']+['fixture']
    entries = [m+'_test.lsrk' for m in roots]
    report = json.loads(run(2,'native',[laser,'test',*entries,'--json']))
    assert report['ok'] and report['passed'] and all(e['status']=='complete' for e in report['entries'])
    assert [Path(e['path']).name for e in report['entries']]==entries
    evidence['rungs']['2'][-1].update(passed=report['passed'], failed=report['failed'])
    for module in roots:
        wasm_replay('graph_'+module,[module])
    integrate()
    for module in modules:
        if module in sections:
            from audit import section_sample
            section_sample(module)
        else:
            checked_sample(module)


def integrate():
    from cases import harvest_cases, stock
    from adapter.install import install
    from adapter.suite import compare, suite
    from adapter.controls import controls
    run(3,'stock_tree',['python3',stock,'stock'])
    assert harvest_cases()==(oracle/'inputs.jsonl').read_text()
    baseline=suite(False)
    install(['sources','static_data','load','data',*sections])
    controls()
    compare(baseline,suite(True))
    for rung in evidence['rungs'].values():
        for step in rung:
            if 'TMPDIR' in step.get('env',{}):
                step['env']['TMPDIR']='$CARGO_TARGET_DIR/../graph-fixtures'
    evidence['integration_scope']='Partial calls only. No whole-file replacement.'


if __name__=='__main__':
    if 'bench' in sys.argv:
        main()
    else:
        finish(main)
