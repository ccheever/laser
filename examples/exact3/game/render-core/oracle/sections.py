"""Measure shared operations in isolation against optimized Rust."""
from pathlib import Path
import csv
import os
import json
import random
import statistics
import subprocess
import sys

def section(name,work):
    game=Path(os.environ['RUST_TREE'])/'game'
    harness=Path(__file__).parent/(name+'.rs')
    command=['rustc','--edition=2021','-O','-C','codegen-units=1','-C','overflow-checks=yes',
             harness.resolve(),'-Lnative='+str(work),'-lstatic=joined','-o',work/name]
    if name=='allocation_section':
        import runpy
        d=harness.parents[1]/'device/oracle'
        runpy.run_path(str(d/'original.py'))['prepare'](work,game/'render-core/src')
        (work/'allocation_reference.rs').write_bytes((d/'allocation_reference.rs').read_bytes())
    if name=='hint_section':
        src=(game/'render-core/src/gpu/pipelines.rs').read_text()
        body=src[src.index('    pub fn pipeline_hints('):]
        body=body[:body.index('\n}\n')]
        (work/'hint_body.rs').write_text('impl Renderer {\n'+body+'\n}\n')
    if name=='lazy_section':
        src=(game/'render-core/src/gpu/pipelines.rs').read_text()
        body=src[src.index('    pub fn ensure_pipeline('):src.index('    fn write_pipeline(')]
        body+=src[src.index('    fn scan_lazy('):src.index('\n}\n\nimpl crate::Renderer')]
        (work/'lazy_body.rs').write_text('impl Gpu {\n'+body+'\n}\n')
        (work/'lazy_reference.rs').write_bytes((harness.parents[1]/'device/oracle/lazy_reference.rs').read_bytes())
    if name=='msaa_section':
        src=(game/'render-core/src/gpu/msaa.rs').read_text()
        (work/'release_body.rs').write_text(src[src.index('fn release('):src.index('/// Lets go of the colour')])
        (work/'release_reference.rs').write_bytes((harness.parents[1]/'device/oracle/release_reference.rs').read_bytes())
    if name=='cache_section':
        src=(game/'render-core/src/buffers.rs').read_text()
        pair=src[src.index('#[derive(Default)]\npub struct FramePosePair'):src.index("/// A producer's view-local")]
        (work/'pinned_pair.rs').write_text(pair.replace('crate::poses::','poses::'))
        fixture=(harness.parents[1]/'device/oracle/pair_reference.rs').read_text()
        (work/'cache_sink.rs').write_text(fixture.split('pub fn trace(')[0])
    if name=='emit_section':
        src=(game/'render-core/src/gpu/emit.rs').read_text()
        body=src[src.index('    #[inline(never)]\n    pub fn batch_clipped'):]
        (work/'stock_clipped.rs').write_text('impl Emit {\n'+body)
    if name=='zero_section':
        src=(game/'render-core/src/zero_base.rs').read_text()
        find=src[src.index('    pub(crate) fn find('):src.index('    pub(crate) fn release_groups(')]
        (work/'stock_lookup.rs').write_text('impl Stock {\n'+find+'}\n')
    if name in ('slot_section','zero_section','msaa_section','name_section'):
        build=subprocess.check_output(['cargo','build','--offline','--locked','--release',
            '--message-format=json','-p','exact-game-render-core'],cwd=game,text=True)
        files=[f for row in build.splitlines() if row.startswith('{')
               for f in json.loads(row).get('filenames',[])]
        crate='exact_gpu_device' if name in ('zero_section','msaa_section') else 'exact_game_core'
        rlib=next(f for f in files if 'lib'+crate+'-' in f and f.endswith('.rlib'))
        command+=['--extern',crate+'='+rlib]
        command+=['-Ldependency='+p for p in sorted({str(Path(f).parent) for f in files})]
    subprocess.run(command,env=dict(os.environ,OUT_DIR=str(work)),cwd=game,check=True)
    output=subprocess.check_output([work/name],cwd=work,text=True)
    (work/(name+'.csv')).write_text(output)
    rows=list(csv.DictReader(output.splitlines()))
    assert len(rows)==21 and len(set(r['digest'] for r in rows))==1
    for ref in ('stock_ns','equivalent_ns'):
        rng=random.Random(412)
        ratios=[100*(int(r['k_ns'])/int(r[ref])-1) for r in rows]
        medians=sorted(statistics.median(rng.choices(ratios,k=len(rows))) for _ in range(10000))
        print(name,ref,statistics.median(ratios),medians[250],medians[9750])

if __name__=='__main__':
    work=Path(sys.argv[1]).resolve()
    for name in sys.argv[2:]:
        section(name,work)
