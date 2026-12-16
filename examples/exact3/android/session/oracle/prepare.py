import shutil
from pathlib import Path
def prepare(crate,rust):
    import worker
    worker.restore(crate.parents[1],rust)
    if (crate/'build.rs').is_file(): (crate/'build.rs').unlink()
    shutil.copytree(rust/'android/session',crate,dirs_exist_ok=True)
    examples=crate/'examples'
    examples.mkdir(exist_ok=True)
    signed=(crate/'src/jni/delivery_entries.rs').read_text()
    (examples/'signed.inc').write_text(signed[signed.index('pub fn parse_nonneg'):signed.index('pub fn prior_from_jlong')])
    text=(crate/'tests/runtime_vector.rs').read_text()
    chart=text[text.index('    let valid'):text.index('    assert_eq!(scene.ops')]
    chart+='    targets(targets);\n'.replace('targets(targets)','crate::targets(targets)')
    chart+='    println!("wire\\t{}\\t0",hex(&wire));\n'
    (examples/'chart.inc').write_text('{\n'+chart+'    scene\n}\n')
    bomb=text[text.index('    let dash_bomb'):text.index('    assert!(Hwui')]
    bomb+='''    for w in [&wire, &vec![0; 70_000]] {
        let error=HwuiVectorScene::decode(w,0,0,"",false).unwrap_err();
        println!("wire\\t{}\\t{}",if w.len()>65536 {"huge".to_string()} else {hex(w)},ERRORS.iter().position(|s| *s==error).unwrap());
    }
'''
    (examples/'bomb.inc').write_text('{\n'+bomb+'}\n')
    errors=Path('oracle/adapter/tape.rs').read_text().split('const ERRORS:')[1]
    (examples/'harvest.rs').write_text(Path('oracle/harvest.rs').read_text()+Path('oracle/state.rs').read_text()+Path('oracle/facade.rs').read_text()+'\nconst ERRORS:'+errors)

def generated(run,work,crate):
    import os,json
    examples=crate/'examples'
    src=examples/'generate.rs'
    runtime=(crate/'src/runtime_vector.rs').read_text()
    projection=('mod projected {\nuse exact_android_session::runtime_vector::{HwuiDrawOp,HwuiHitTarget};\n'
                +runtime[runtime.index('pub struct HwuiVectorScene'):runtime.index('fn resolve_paint')]
                +Path('oracle/adapter/tape.rs').read_text()+Path('oracle/adapter/runtime.rs').read_text()+'}\n')
    projection+=('trait Projected { fn projected_record(&self)->Vec<u8>; }\nimpl Projected for Drain {\n'
                 +Path('oracle/adapter/control.rs').read_text().replace('pub fn control_record','fn projected_record'))
    src.write_text(projection+''.join(Path('oracle/'+name+'.rs').read_text()
                                      for name in ('generate','extents','scenes','stream')))
    errors=Path('oracle/adapter/tape.rs').read_text().split('const ERRORS:')[1]
    (examples/'errors.inc').write_text('const ERRORS:'+errors)
    data=next(line.split('\t')[1] for line in Path('oracle/vectors.tsv').read_text().splitlines() if line.startswith('wire\t') and line.endswith('\t0'))
    (examples/'chart.bin').write_bytes(bytes.fromhex(data))
    os.environ['ANDROID_BINDINGS']=str(work/'abi/android_session.rs')
    try:
        output=run('cargo','rustc','--offline','--locked','-p','exact-android-session','--all-features','--example','generate','--message-format=json','--','-C','opt-level=3','-L',work,'-l','static=android_session',cwd=work/'workspace')
        exe=next(r['executable'] for r in map(json.loads,output.splitlines()) if r.get('executable') and r['target']['name']=='generate')
        libm=next(f for msg in map(json.loads,output.splitlines()) if msg.get('target',{}).get('name')=='libm'
                  for f in msg.get('filenames',[]) if f.endswith('.rlib'))
        run('rustc','--edition=2021','-C','opt-level=3','-C','panic=abort','--extern','libm='+libm,
            '-L',work,'-lstatic=android_session','oracle/floats.rs','-o',work/'floats')
        floats=json.loads(run(work/'floats'))
        counts,wires,guards,control,adjacent,scrubs=json.loads(run(exe,cwd=work/'workspace'))
        assert sum(wires)==counts[1] and min(guards)>0
        assert min(counts)>=1000000
        results=dict(zip(['targets','vector','digest','input','extents'],counts))
        assert control>0
        assert 0<adjacent<counts[0] and sum(scrubs)>=1000000 and min(scrubs)>0
        results['adjacent_negative_targets']=adjacent
        results['scrub_probes']=dict(partitioned=scrubs[0],unpartitioned=scrubs[1])
        results['streamed_controls']=control
        results['wire_outcomes']=wires
        results['wire_boundaries']=guards
        for name,(n,d,ulp) in zip(['ceilf','hypotf'],floats):
            assert n==1000000
            results[name]=dict(libm_matches=n,platform_differences=d,max_ulp=ulp)
        return results
    finally:
        src.unlink(missing_ok=True)
