import os, subprocess, json
from pathlib import Path
s=Path(os.environ['S'])
src=Path(os.environ['RUST_TREE'])/'gpu/bake/src'
deps={}
for line in (s/'artifacts').read_text().splitlines():
    obj=json.loads(line)
    for name in obj.get('filenames',[]):
        if name.endswith(('.rlib','.dylib','.so')):
            deps[obj['target']['name']]=Path(name)
fixtures=(src/'coordinate_one_tests.rs').read_text().split('#[test]')[0]
fixtures=fixtures.replace('use super::match_coordinate_type;', '')
(s/'reflect.rs').write_text((src/'reflect.rs').read_text()+'\n'+Path('oracle/adapter/graph.rs').read_text()+Path('oracle/sampling.rs').read_text())
for module,path in [('reflect',s/'reflect.rs'),('compiler',src/'compiler.rs'),('original',src/'coordinate_one.rs'),('adapter',Path('oracle/adapter/coordinate_one.rs').resolve())]:
    fixtures+=f'#[path="{path}"] mod {module};\n'
(s/'ledger.rs').write_text((src/'game.rs').read_text()+'\n'+Path('oracle/adapter/ledger.rs').read_text()+Path('oracle/ledger.rs').read_text())
fixtures+=f'#[path="{s}/ledger.rs"] mod ledger;\n'
dx=(src/'dxil.rs').read_text()
fixtures+='use std::collections::BTreeMap;\n'+dx[dx.index('const SAMPLER_INDEX_SPACE'):dx.index('pub struct DxilCompiler')]+dx[dx.index('fn direct_samplers'):dx.index('/// Translates one entry')]
(s/'fixtures.rs').write_text(fixtures)
cmd=['rustc','-O','--edition=2024','oracle/main.rs','-o',str(s/'oracle'),'-L',str(s),'-lstatic=bake']
for path in sorted(set(p.parent for p in deps.values())):
    cmd+=['-L','dependency='+str(path)]
for name in ['exact_gpu_bake','exact_gpu_manifest','exact_gpu_device','spirv','naga']:
    cmd+=['--extern',name+'='+str(deps[name])]
subprocess.run(cmd,check=True)
