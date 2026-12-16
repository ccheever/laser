import pack,os,shutil,subprocess,sys
from pathlib import Path
def run(n):
    d=Path(os.environ['TMPDIR'])/'joined'
    src=Path(os.environ['RUST_TREE'])/'apple/tool/src'
    shutil.copy('oracle/plan_cases.rs',d)
    s=(src/'selection.rs').read_text().replace('../../../',str(src.parents[2])+'/')
    for mod in ['canvas','fields']:
        s=s.replace(f'mod {mod};',f'#[path="{src}/selection/{mod}.rs"] mod {mod};')
    (d/'selection.rs').write_text(s.replace('../../link_table.rs',str(src.parent.parent/'link_table.rs')))
    b=(src/'build/prebuilt.rs').read_text()
    ref=b[b.index('include!'):b.index('#[cfg(test)]')]+b[b.index('pub(super) enum ResidentKind'):b.index('    pub(super) fn draws')]+ '}\n'
    (d/'reference.rs').write_text('use crate::Result;\n'+ref.replace('../../../link_table.rs',str(src.parent.parent/'link_table.rs')))
    cmd=pack.compile_cmd('plan_cases')+['-O','-L.','-lstatic=at']
    for name in ['exact_core_link','exact_core_plan','exact_schema','exact_scene','exact_scene_images','exact_engine_origin','exact_engine_carrier']:
        lib=max(Path(os.environ['CARGO_TARGET_DIR']).glob('debug/**/lib'+name+'-*.rlib'),key=lambda p:p.stat().st_mtime)
        cmd+=['--extern',name+'='+str(lib)]
    subprocess.run(cmd,cwd=d,check=True)
    total,valid=map(int,subprocess.check_output(['./plan_cases',str(n)],cwd=d).split())
    assert total==n and 0<valid<n
    return dict(command='python3 -B oracle/plan_cases.py '+str(n),seed=17,registry=total,for_plan=total,valid_plan=valid)
if __name__=='__main__':print(run(int(sys.argv[1])))
