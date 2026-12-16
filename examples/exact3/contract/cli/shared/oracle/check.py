"""Join every published K seam through a single test root on both targets."""
from collections import defaultdict
from pathlib import Path
import re
import shutil
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import audit, evidence, finish, laser, oracle, repo, run, rust, work


def main():
    from stage_session import stage_session
    stage_session(repo.parent,work)
    from stage_hatches import stage_hatches
    stage_hatches(repo.parent,work)
    from stage_builder import stage_builder
    stage_builder(repo.parent,work)
    for name in ("records.lsrk", "plan.lsrk"):
        shutil.copyfile(repo.parent/"vendor/plan/shared"/name,work/name)
    from stage_sources import stage_sources
    stage_sources(repo.parent,work)
    from stage_publish import stage_publish
    stage_publish(repo.parent,work)
    for module in ("syntax/shared/document", "types/shared/checked"):
        path = repo.parent / "vendor/contract" / (module + ".lsrk")
        shutil.copyfile(path, work / path.name)
    shutil.copyfile(oracle/"providers/style_tree.lsrk",work/"style_tree.lsrk")
    from stage_bake import stage_bake
    stage_bake(repo.parent,work)
    version=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    evidence['rustc_version']=version
    assert version.split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    shutil.copyfile(repo.parent/'shared.lsrk',work/'shared.lsrk')
    for path in (repo.parent/'paths/workspace_policy.lsrk',
                 repo.parent/'vendor/base/text.lsrk'):
        shutil.copyfile(path,work/path.name)
    for name,prefix in [('context','CLI_CX_'),('source_table','CLI_SRC_'),
                        ('layout_frames','CLI_FRAME_')]:
        run(2,name+'_methods',['python3',oracle/(name+'.py')])
        shutil.copyfile(oracle/(name+'.rs'),work/(name+'.rs'))
        run(2,name+'_compile',['rustc','--edition=2024',name+'.rs','-o',name])
        trace=run(2,name+'_observations',['./'+name])
        answers=[line for line in (repo/(name+'_test.lsrk')).read_text().splitlines()
                 if line.startswith('const '+prefix)]
        assert answers and trace.splitlines()==answers
        evidence['rungs']['2'][-1]['observations']=len(answers)
    imports=defaultdict(set)
    bodies=[]
    modules=[]
    for path in sorted(repo.glob('*.lsrk')):
        if path.name == 'shared.lsrk':
            assert path.samefile(repo.parent/'shared.lsrk')
            continue
        shutil.copyfile(path,work/path.name)
        if not path.stem.endswith('_test'):
            modules.append(path.stem)
            continue
        for line in path.read_text().splitlines():
            if line.startswith('from '):
                src,names=line.split(' import ')
                imports[src].update(n.strip() for n in names.split(','))
            else:
                bodies.append(line)
    assert modules and all((repo/(m+'_test.lsrk')).is_file() for m in modules)
    tests=[re.fullmatch(r'pub fn (test_cli_\w+)\(\) -> bool:',line)[1]
           for line in bodies if line.startswith('pub fn test_')]
    assert len(set(tests))==len(tests)>0
    header=[src+' import '+', '.join(sorted(names)) for src,names in sorted(imports.items())]
    root='cli_shared_test.lsrk'
    (work/root).write_text('\n'.join(header+bodies)+'\n')
    evidence['modules']=modules
    evidence['tests']=tests
    run(1,'verify_join',[laser,'verify',root,'--lean'])
    run(1,'native_join',[laser,'build',root,'--lean','--release','--static-lib','libcli_shared.a'])
    run(2,'native_tests',[laser,'test',root])
    assert evidence['rungs']['2'][-1]['passed']==len(tests)
    exports=[arg for name in tests for arg in ('--wasm-export','laser_'+name)]
    run(1,'wasm_join',[laser,'build',root,'--lean','--release','--target=wasm32',*exports,'-o','cli_shared.wasm'])
    output=run(2,'wasm_tests',['node',oracle/'wasm.js','cli_shared.wasm',*tests])
    assert output.splitlines()==tests
    evidence['rungs']['2'][-1]['passed']=len(tests)
    for name in modules:
        audit(name)


finish(main)
