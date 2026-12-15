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
            return (match[0]+'\n    static ONCE: std::sync::Once = std::sync::Once::new();'
                    +'\n    ONCE.call_once(|| println!("called '+match[1]+'"));')
        code=re.sub(r'pub fn (gp_\w+)\([^{}]+?\) -> [^{]+\{(?:(?!\npub fn ).)*?LaserError::from_status\(st\)\?;',traced,code,flags=re.S)
        unit=work/(name+'.rs')
        unit.write_text(code)
        lib=work/('lib'+name+'.rlib')
        run('rustc','--edition=2021','--crate-type=rlib','--crate-name='+name,unit,'-L',s,'-lstatic='+archive,'-o',lib)
        links.extend(['--extern',name+'='+str(lib)])
    expected=set('gp_blur_samples gp_box_pass gp_map_point gp_device_points gp_raster gp_lookup_step gp_lookup_byte gp_row_at gp_save gp_restore gp_push_clip gp_stroke gp_gaussian_weights gp_exgl_error gp_decode_exgl gp_encode_exgl_v3 gp_unbounded gp_reads_destination gp_vertex_layout gp_append gp_visit gp_default_style gp_take gp_matrix gp_fits gp_cached gp_glyph_mask gp_sample gp_dimension gp_uniform gp_blur_group gp_blur_offset gp_close_copies gp_entry'.split())
    restored={'gp_blur_samples','gp_box_pass','gp_raster','gp_lookup_step','gp_lookup_byte','gp_row_at','gp_save','gp_restore','gp_push_clip','gp_stroke','gp_gaussian_weights','gp_uniform'}
    # Run the identical assertions on an independent, stock Rust source copy.
    stock=work/'stock'
    shutil.copytree(r/'src',stock,dirs_exist_ok=True)
    with (stock/'lib.rs').open('a') as f:
        f.write('\n'+Path('oracle/bypass.rs').read_text())
    run('rustc','--edition=2024','--crate-name=exact_gpu_painter',stock/'lib.rs',
        '--extern','exact_gpu_device='+str(artifacts.device()),'-L','dependency='+str(artifacts.device().parent),
        '-o',work/'stock_probe')
    run(work/'stock_probe')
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

    # Exercise the unchanged internal tests with the same instrumented
    # bindings. A Rust body can return the right answer without using K.
    exe=work/'called_tests'
    run('rustc','--edition=2024','--test','--crate-name=exact_gpu_painter',
        s/'adapted/gpu/painter/src/lib.rs','--extern','exact_gpu_device='+str(artifacts.device()),
        '-L','dependency='+str(artifacts.device().parent),*links,'-o',exe)
    output=run(exe,'--nocapture','--include-ignored','--test-threads=1')
    calls=set(re.findall(r'called (gp_\w+)',output))
    required=set(Path('oracle/required-calls.txt').read_text().split())
    assert required<=calls,('Unit tests skipped K',required-calls)
    print('Unit calls',len(calls),sorted(calls))
    e['bypass']['unit_calls']=sorted(calls)

    # The required lists persist if a Rust reversion removes a call site.
    # Also refuse any new direct binding that neither probe exercised.
    adapter=(s/'adapted/gpu/painter/src').glob('*.rs')
    targets=set(re.findall(r'gp_\w+::(gp_\w+)', '\n'.join(p.read_text() for p in adapter)))
    observed=calls|set(e['bypass']['called'])
    assert targets<=observed,('Unexercised adapter bindings',targets-observed)
    e['bypass']['distinct_bindings']=len(observed)
