"""Require successful FFI calls even when the Rust fallback answers correctly."""
import artifacts, re, shutil
from pathlib import Path

def verify(s,r,run,e):
    work=s/'bypass'
    work.mkdir(exist_ok=True)
    links=[]
    for name,file,archive in [('gp_k','abi/painter','gp'),('gp_engine','engine_abi/engine','engine'),
                              ('gp_exgl','exgl_abi/exgl','exgl'),('gp_copy','copy_abi/copy_plan','copy_plan'),
                              ('gp_driver','driver_abi/driver','driver')]:
        code=(s/(file+'.rs')).read_text()
        # Instrument the successful status return in a test-only binding.
        def traced(match):
            return match[0]+'\n    println!("called '+match[1]+'");'
        code=re.sub(r'pub fn (gp_\w+)\([^{}]+?\) -> [^{]+\{(?:(?!\npub fn ).)*?LaserError::from_status\(st\)\?;',traced,code,flags=re.S)
        unit=work/(name+'.rs')
        unit.write_text(code)
        lib=work/('lib'+name+'.rlib')
        run('rustc','--edition=2021','--crate-type=rlib','--crate-name='+name,unit,'-L',s,'-lstatic='+archive,'-o',lib)
        links.extend(['--extern',name+'='+str(lib)])
    expected=set('gp_blur_samples gp_box_pass gp_map_point gp_device_points gp_raster gp_lookup_step gp_lookup_byte gp_row_at gp_save gp_restore gp_push_clip gp_stroke gp_gaussian_weights gp_decode_exgl gp_encode_exgl_v3 gp_unbounded gp_reads_destination gp_vertex_layout gp_append gp_visit'.split())
    restored={'gp_blur_samples','gp_box_pass','gp_raster','gp_lookup_step','gp_lookup_byte','gp_row_at','gp_save','gp_restore','gp_push_clip','gp_stroke','gp_gaussian_weights'}
    for fallback in (False,True):
        src=work/'src'
        shutil.copytree(s/'adapted/gpu/painter/src',src,dirs_exist_ok=True)
        if fallback:
            for name in ['blur','clip','stroke','gpu_blur','raster']:
                shutil.copyfile(r/'src'/(name+'.rs'),src/(name+'.rs'))
        with (src/'lib.rs').open('a') as f:
            f.write('\n'+Path('oracle/bypass.rs').read_text())
        exe=work/'probe'
        run('rustc','--edition=2024','--crate-name=exact_gpu_painter',src/'lib.rs',
            '--extern','exact_gpu_device='+str(artifacts.device()),'-L','dependency='+str(artifacts.device().parent),
            *links,'-o',exe)
        calls=set(re.findall(r'^called (gp_\w+)$',run(exe),re.M))
        missing=expected-calls
        if fallback:
            assert missing==restored,('Rust reversion did not trip call check',missing)
            e['bypass']['rust_reversion_missing']=sorted(missing)
        else:
            assert not missing,('Adapter skipped K',missing)
            e['bypass']=dict(called=sorted(calls),required=sorted(expected))
        print('Rust fallback' if fallback else 'Adapted',len(calls),'distinct K calls, missing',sorted(missing))
