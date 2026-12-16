"""Require successful FFI calls even when the Rust fallback answers correctly."""
import adapter, artifacts, os, perturb, re, shutil, subprocess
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
        code=re.sub(r'pub fn (gp_\w+)\([^{}]+?\) -> [^{]+\{(?:(?!\npub fn ).)*?LaserError::from_status\(st\)\?;',perturb.instrument,code,flags=re.S)
        if name=='gp_k':
            # Flip a successful K result only after the comparison has finished.
            at=code.index('    Ok(out_ret)',code.index('pub fn gp_lookup_byte('))
            code=code[:at]+"""    if crate::FLIP_MASK.load(std::sync::atomic::Ordering::Relaxed) { out_ret ^= 1; }
"""+code[at:]+'\npub static FLIP_MASK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);\n'
        unit=work/(name+'.rs')
        unit.write_text(code)
        lib=work/('lib'+name+'.rlib')
        run('rustc','--edition=2021','--crate-type=rlib','--crate-name='+name,unit,'-L',s,'-lstatic='+archive,'-o',lib)
        links.extend(['--extern',name+'='+str(lib)])
    lookup(s,r,work,links,run,e)
    expected=set('gp_refusal gp_find gp_place gp_cache_budget gp_cache_count gp_bank_room gp_read_cache gp_pack_cache gp_staging gp_enqueue gp_dequeue gp_forget gp_blur_samples gp_box_pass gp_map_point gp_device_points gp_raster gp_lookup_start gp_lookup_step gp_lookup_byte gp_row_at gp_save gp_restore gp_push_clip gp_stroke gp_gaussian_weights gp_exgl_error gp_decode_exgl gp_encode_exgl_v3 gp_unbounded gp_reads_destination gp_vertex_layout gp_append gp_visit gp_default_style gp_take gp_matrix gp_fits gp_cached gp_glyph_mask gp_sample gp_dimension gp_uniform gp_blur_group gp_blur_offset gp_close_copies gp_entry'.split())
    restored={'gp_blur_samples','gp_box_pass','gp_raster','gp_lookup_start','gp_lookup_step','gp_lookup_byte','gp_row_at','gp_save','gp_restore','gp_push_clip','gp_stroke','gp_gaussian_weights','gp_uniform'}
    # Run the identical assertions on an independent, stock Rust source copy.
    stock=work/'stock'
    shutil.copytree(r/'src',stock,dirs_exist_ok=True)
    with (stock/'lib.rs').open('a') as f:
        f.write('\n'+Path('oracle/bypass.rs').read_text()+Path('oracle/clip_growth.rs').read_text())
    run('rustc','--edition=2024','--crate-name=exact_gpu_painter',stock/'lib.rs',
        '--extern','exact_gpu_device='+str(artifacts.device()),'-L','dependency='+str(artifacts.device().parent),
        '-o',work/'stock_probe')
    def cache_rows(output):
        return [line for line in output.splitlines() if line.startswith('atlas ')]
    def refusal_rows(output):
        return [line for line in output.splitlines() if line.startswith('refusal ')]
    run("cc","-O2","oracle/peak.c","-o",work/"peak")
    def growth(exe,depth):
        lines=run(work/'peak',exe,str(depth)).splitlines()
        [result]=[line for line in lines if line.startswith("clip ")]
        return result,int(lines[-1])
    stock_output=run(work/'stock_probe')
    messages=refusal_rows(stock_output)
    assert len(set(messages))==20
    e['refusal_comparisons']=len(messages)
    reference=cache_rows(stock_output)
    assert len(reference)==512
    e['cache_comparisons']=len(reference)
    def sites(output):
        return set(re.findall(r'called (gp_\w+ [\w.]+:\d+:\d+)',output))

    for variant in ('adapted','single','discard','five'):
        src=work/'src'
        shutil.copytree(s/'adapted/gpu/painter/src',src,dirs_exist_ok=True)
        if variant in ('single','discard'):
            # Restore just one caller of gp_ink. Preserve line numbering for
            # every subsequent site so the set difference is unambiguous.
            original=(r/'src/gpu_blur.rs').read_text()
            start=original.index('{',original.index('fn premul_color('))+1
            body=original[start:original.index('\n}',start)]
            if variant=='single':
                adapter.replace(src/'gpu_blur.rs','fn premul_color(',' '.join(body.split())+'\n\n')
            else:
                # The call and its successful status check remain. Replace
                # only the returned pixels with the unmodified Rust body.
                path=src/'gpu_blur.rs'
                data=path.read_text()
                pos=data.index('dst.map(f32::from_bits)',data.index('fn premul_color('))
                path.write_text(data[:pos]+data[pos:].replace('dst.map(f32::from_bits)',' '.join(body.split()),1))
        if variant=='five':
            for name in ['blur','clip','stroke','gpu_blur','raster']:
                shutil.copyfile(r/'src'/(name+'.rs'),src/(name+'.rs'))
        with (src/'lib.rs').open('a') as f:
            f.write('\n'+Path('oracle/bypass.rs').read_text()+Path('oracle/clip_growth.rs').read_text())
        exe=work/(variant+'_probe')
        run('rustc','--edition=2024','--crate-name=exact_gpu_painter',src/'lib.rs',
            '--extern','exact_gpu_device='+str(artifacts.device()),'-L','dependency='+str(artifacts.device().parent),
            *links,'--cfg','adapted_probe','-o',exe)
        output=run(exe)
        assert refusal_rows(output)==messages,('Refusal mismatch',variant)
        assert cache_rows(output)==reference,('Atlas mismatch',variant)
        found=sites(output)
        calls={item.split()[0] for item in found}
        missing=expected-calls
        if variant=='single':
            lost=probe-found
            assert calls==set(e['bypass']['called']) and not found-probe
            assert len(lost)==1 and next(iter(lost)).startswith('gp_ink gpu_blur.rs:'),lost
            e['bypass']['single_reversion']=dict(called=sorted(calls),lost=sorted(lost))
        elif variant=='discard':
            assert found==probe
            [site]=e['bypass']['single_reversion']['lost']
            result=subprocess.run([exe],env=dict(os.environ,GP_CHANGE_SITE=site),
                                  text=True,capture_output=True,check=True)
            assert 'changed '+site in result.stderr.splitlines()
            assert result.stdout==output
            e['bypass']['discarded_result']=site
        elif variant=='five':
            lost=probe-found
            assert 'gp_ink' in calls and any(x.startswith('gp_ink gpu_blur.rs:') for x in lost)
            e['bypass']['rust_reversion_lost_sites']=sorted(lost)
            assert missing==restored,('Rust reversion did not trip call check',missing)
            e['bypass']['rust_reversion_missing']=sorted(missing)
        else:
            e['clip_growth']=[]
            for depth in (2000,8000):
                answer,stock_kib=growth(work/'stock_probe',depth)
                actual,adapted_kib=growth(exe,depth)
                assert actual==answer and int(actual.split()[2])>0
                e['clip_growth'].append(dict(depth=depth,stock_kib=stock_kib,adapted_kib=adapted_kib,
                    spans=int(actual.split()[2]),digest=actual.split()[3]))
            print('Clip growth',e['clip_growth'])
            probe=found
            assert not missing,('Adapter skipped K',missing)
            e['bypass']=dict(called=sorted(calls),required=sorted(expected))
        print(variant,len(calls),'distinct K calls, missing',sorted(missing))

    # Exercise the unchanged internal tests with the same instrumented
    # bindings. A Rust body can return the right answer without using K.
    exe=work/'called_tests'
    run('rustc','--edition=2024','--test','--crate-name=exact_gpu_painter',
        s/'adapted/gpu/painter/src/lib.rs','--extern','exact_gpu_device='+str(artifacts.device()),
        '-L','dependency='+str(artifacts.device().parent),*links,'-o',exe)
    output=run(exe,'--nocapture','--include-ignored','--test-threads=1')
    calls=set(re.findall(r'called (gp_\w+)',output))
    # Insertion now calls gp_find, gp_place and gp_staging internally.
    # Require the fused K calls in unit tests and the three direct calls
    # (insert_with and staging) in the API probe above.
    required=set(Path('oracle/required-calls.txt').read_text().split())
    assert required<=calls,('Unit tests skipped K',required-calls)
    print('Unit calls',len(calls),sorted(calls))
    e['bypass']['unit_calls']=sorted(calls)

    # The required lists persist if a Rust reversion removes a call site.
    # Also refuse any new direct binding that neither probe exercised.
    targets=set()
    for path in (s/'adapted/gpu/painter/src').glob('*.rs'):
        for i,line in enumerate(path.read_text().splitlines(),1):
            for m in re.finditer(r'gp_\w+::(gp_\w+)\(',line):
                targets.add(f'{m[1]} {path.name}:{i}:{m.start()+1}')
    observed=sites(output)|probe
    print('Sites',len(targets),len(observed),'missing',sorted(targets-observed),'extra',sorted(observed-targets))
    required_sites=set(Path('oracle/required-sites.txt').read_text().splitlines())
    assert targets==required_sites,('Adapter call sites changed',required_sites-targets,targets-required_sites)
    assert targets==observed,('Unexercised adapter sites',targets-observed,observed-targets)
    e['perturbations']=perturb.verify(work,probe,output,targets,
        lambda text: refusal_rows(text)!=messages or cache_rows(text)!=reference)
    e['bypass']['sites']=sorted(observed)
    e['bypass']['distinct_bindings']=len({x.split()[0] for x in observed})

def lookup(s,r,work,links,run,e):
    from adapter.wrapper import overflow_cfg
    e['lookup']={}
    for profile,flags,checked in [('release',['-O'],False),('checked',['-O','-C','overflow-checks=on'],True),
                                  ('debug',[],True),('wrapping',['-Coverflow-checks=off'],False)]:
        for adapted in (False,True):
            src=work/'lookup'
            shutil.copytree(s/'adapted/gpu/painter/src' if adapted else r/'src',src,dirs_exist_ok=True)
            with (src/'lib.rs').open('a') as f:
                f.write('\n'+Path('oracle/lookup.rs').read_text())
            extra=[*links,*overflow_cfg(flags),'--cfg','adapted_probe'] if adapted else []
            exe=work/'lookup_probe'
            run('rustc','--edition=2024','--crate-name=exact_gpu_painter',src/'lib.rs',*flags,
                '--extern','exact_gpu_device='+str(artifacts.device()),'-L','dependency='+str(artifacts.device().parent),
                *extra,'-o',exe)
            rows=[line[5:] for line in run(exe).splitlines() if line.startswith('mask ')]
            if not adapted:
                assert len(rows)==8199 and rows[:7]==['panic' if checked else '0']*6+['7'],rows[:7]
                reference=rows
            else:
                assert rows.pop()=='perturbation observed'
                assert len(rows)==len(reference)
                for i,(expected,got) in enumerate(zip(reference,rows)):
                    assert expected==got,(profile,i,expected,got)
                e['lookup'][profile]=dict(compared=len(rows),panics=rows.count('panic'),perturbation=True)
                print('Mask lookup',profile,e['lookup'][profile])
