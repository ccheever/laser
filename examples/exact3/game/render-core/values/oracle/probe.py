"""Run every renderer refusal in both profiles and every ABI entry under a bypass."""
from pathlib import Path
import os
import json
import re
import subprocess
from original import calls, view_modules

here = Path(__file__).resolve().parent


# Inject after a successful K call. A Rust fallback using the original
# result instead of the returned words must lose this negative control.
replacements = {
    'rc_screen_matrix': 'words[0]=0;',
    'rc_camera_at': 'mixed[0]=0x3f800000;',
    'rc_view_build': 'm[0]=0;',
    'rc_view_project': 'dst[0]=0x7fc00000;',
    'rc_mirrored': 'm[5]=0;',
    'rc_fault_active': 'out_ret=!out_ret;',
    'rc_place_equal': 'out_ret=!out_ret;',
    'rc_list': 'header[1]=0;',
    'rc_layout': 'dst[0]=88;',
    'rc_refusal_name': 'dst[0]=88;',
    'rc_refusal': 'if !delivery { dst[5]=88; } else { dst[0]=88; }',
    'rc_receipt_part': 'dst[0]=42;',
}


def screen(src):
    return re.search(r'^pub\(crate\) fn screen_matrix\(.*?^}',(src/'schedule.rs').read_text(),re.M|re.S)[0]


def modules(src, pinned):
    parts = view_modules(pinned)
    imports = '' if src==pinned else 'use crate::rc_native as k;'
    parts.append('mod schedule {'+imports+screen(src)+'}')
    for name in ['looks','view','refusal']:
        parts.append(f'#[path="{src}/{name}.rs"] mod '+('actual' if name=='refusal' else name)+';')
    parts.append(f'#[path="{src.parents[1]}/data/src/refusal.rs"] mod wire;')
    mask = (src/'renderer.rs').read_text().split('fn fault(&self, fault: RenderFault) -> bool {')[1].split('    }')[0]
    parts.append('fn mask(faults:u128,fault:u32)->bool {'+mask.replace('self.faults','faults')+'}')
    parts.append('fn diagnostics(){')
    for index, name, fields, _ in calls(pinned, False):
        call = f"actual::{name}({','.join(fields)})"
        if name == 'pixel_fit':
            call = f'actual::raise_pixel_fit({call})'
        parts.append(f'capture({index},||{call});')
    return '\n'.join(parts+['}'])


def compare(run, work, rust, tree, target):
    # Build the reference without any link flags from the scratch overlay.
    saved = {k: os.environ.pop(k) for k in ('RUSTFLAGS','RUSTDOCFLAGS','CARGO_TARGET_DIR')}
    os.environ['CARGO_TARGET_DIR'] = str(target)
    try:
        log = run('cargo','build','--offline','--locked','--release','--message-format=json',
                  '-p','exact-game-render-core',cwd=rust/'game')
    finally:
        os.environ.update(saved)
    artifacts = [json.loads(row) for row in log.splitlines() if row.startswith('{')]
    libs = {r['target']['name']:p for r in artifacts for p in r.get('filenames',[]) if p.endswith('.rlib')}
    flags = ['-Ldependency='+d for d in sorted({str(Path(p).parent) for r in artifacts for p in r.get('filenames',[])})]
    for name in ['exact_game_core','exact_gpu_device']:
        flags.extend(['--extern',name+'='+libs[name]])
    os.environ['CARGO_PKG_NAME']='exact-game-render-core'
    entries = set()
    for path in [*(here/'adapter').glob('*.rs'), here/'prepare.py']:
        entries.update(re.findall(r'\b(?:k|rc_native)::(rc_\w+)\(',path.read_text()))
    entries.update(re.findall(r'\bk::(rc_\w+)\(',screen(tree/'game/render-core/src')))
    pinned = rust/'game/render-core/src'
    assert set(replacements)==entries, entries
    trace = set()
    controls = {}
    result = {}
    vectors=(here/'vectors.txt').read_bytes()
    (work/'vectors.txt').write_bytes(vectors)
    for profile in ['development','delivery']:
        for variant, folder in [('stock',rust),('adapter',tree)]:
            src = folder/'game/render-core/src'
            prefix = ''
            if variant=='adapter':
                prefix = (src/'lib.rs').read_text().splitlines()[-1]+'\n'
            (work/'modules.rs').write_text(prefix+modules(src,pinned))
            (work/'probe.rs').write_bytes((here/'probe.rs').read_bytes())
            exe=work/(profile+'-'+variant)
            cfg=['--cfg','exact_render_delivery_refusals'] if profile=='delivery' else []
            run('rustc','--edition=2021','--crate-name','exact_game_render_core','-C','debug-assertions=yes',
                *cfg,*flags,'-L'+str(target/'rc-ffi'),work/'probe.rs','-o',exe,cwd=rust/'game')
            def probe(mode):
                p=subprocess.run([exe], cwd=work, env=dict(os.environ,RC_CHECK_CALL=mode),
                                 text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
                (work/(exe.name+'-'+mode+'.log')).write_text(p.stderr+p.stdout)
                return p
            p=probe('trace')
            assert p.returncode==0, (exe,p.stderr[-800:])
            if variant=='stock':
                expected=p.stdout
                continue
            if expected!=p.stdout:
                from itertools import zip_longest
                raise AssertionError(next((a,b) for a,b in zip_longest(expected.splitlines(),p.stdout.splitlines()) if a!=b))
            seen=set(re.findall(r'ENTERED (rc_\w+)',p.stderr))
            trace.update(seen)
            for entry in sorted(seen-controls.keys()):
                fault=probe(entry)
                assert 'BYPASSED '+entry in fault.stderr and (fault.returncode or fault.stdout!=expected), entry
                wrong=probe('replace_'+entry)
                assert 'REPLACED '+entry in wrong.stderr and (wrong.returncode or wrong.stdout!=expected), entry
                controls[entry]=profile
            views=len(re.findall('^view_refusal ',expected,re.M))
            assert views==len(re.findall(b'^bad_lens ',vectors,re.M))>0
            result[profile+'_view_refusals']=views
            result[profile+'_accessors']=len(re.findall('^accessors ',expected,re.M))
            assert result[profile+'_accessors']>0
            result[profile]=len(re.findall('^'+profile+' ',expected,re.M))
            result['sink_stops']=len(re.findall('^sink ',expected,re.M))
    assert trace == entries == set(controls), (trace,entries)
    assert result['development']==result['delivery']>0 and result['sink_stops']>1
    print('Compared profiles and sink stops',result,'refused bypasses',len(controls),flush=True)
    return dict(**result,entries=sorted(entries),refused_bypasses=controls,refused_replacements=sorted(controls))
