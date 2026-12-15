"""Inject no-op returns into generated bindings only in disposable test builds."""
from pathlib import Path
import collections,os,re,subprocess,sys,shlex

def binding(work,name):
    source=(work/(name+'.rs')).read_text()
    def probe(match):
        entry=match[1]
        return f'''    if std::env::var_os("IMAGE_ABI_TRACE").is_some() && std::env::var("IMAGE_SKIP").as_deref()==Ok("{entry}") {{
        crate::image_log("skip","{entry}");
        return Ok(out_ret);
    }}
{match[0]}
    crate::image_log("call","{entry}");'''
    text,count=re.subn(r'(?m)^    let st = unsafe \{ laser_((?:web_\w+|cl_images_check_value|plan_code_iter|plan_is_literal))\(.*\) \};\n    LaserError::from_status\(st\)\?;',probe,source)
    assert count>0,name
    dest=work/(name+'_trace.rs')
    dest.write_text(text+r'''
fn image_log(event: &str, name: &str) {
    use std::io::Write;
    if let Some(path)=std::env::var_os("IMAGE_ABI_TRACE") {
        let line=format!("{}\t{}\t{}\n",std::thread::current().name().unwrap_or("-"),event,name);
        std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap()
            .write_all(line.as_bytes()).unwrap();
    }
}
''')
    return dest

def entries(trace):
    data=collections.defaultdict(set)
    for line in trace.read_text().splitlines():
        case,event,api=line.split('\t')
        data[case,event].add(api)
    return data

def guard(expected,actual):
    missing=expected-actual
    if missing: raise AssertionError(sorted(missing))

def skip_checks(work,env,stage,clean):
    observed={}
    exercised={}
    probe=work/'abi_probes'
    cmd=['rustc','--edition=2021','--test','oracle/probes.rs','-L',str(work),
         '--extern','image_plan='+str(work/'libimage_plan.rlib'),
         '--extern','image_k='+str(work/'libimage_k.rlib'),'-o',str(probe)]
    stage['commands'].append(clean(shlex.join(cmd)))
    subprocess.run(cmd,check=True)
    trace=work/'probe.abi'
    trace.write_text('')
    p=subprocess.run([probe],env=dict(env,IMAGE_ABI_TRACE=str(trace)),check=True,capture_output=True,text=True)
    stage['commands'].append(clean(str(probe)))
    (work/'probe.log').write_text('     Running probes.rs ('+str(probe)+')\n'+p.stdout)
    for suite in ['unit','root-assets','probe']:
        raw=(work/(suite+'.log')).read_text()
        binary=re.search(r'(?m)^ +Running [^\n]+\.rs \((.+)\)$',raw)[1]
        if suite=='unit': unit_binary=binary
        tests=entries(work/(suite+'.abi'))
        for (case,event),api in sorted(tests.items()):
            if event!='call' or not re.search(r'(?m)^test '+re.escape(case)+r' \.\.\. ok$',raw): continue
            observed[case]=sorted(api)
            for name in sorted(api):
                exercised.setdefault(name,(binary,case))
    # Require the production paths even when an adapter drops a call entirely.
    required=set(('web_assets_'+x) for x in 'index lookup collect advance inspect begin commit walk dims urls install stamp error fingerprint url_for binding'.split())
    required.update('web_media_'+x for x in 'read next literal quote row runtime wire hooks after_patch'.split())
    required.update('web_img_dims_'+x for x in ('binding','write','decode'))
    required.update(['web_images_name','plan_code_iter','plan_is_literal'])
    required.update(['web_assets_resource','web_assets_url','web_assets_reuse','web_assets_hashed_path','web_assets_link'])
    required.update(['cl_images_check_value','web_assets_chunk','web_assets_finish','web_img_dims_window'])
    invalid=[n for n in observed if n.endswith('::seeded_invalid_image_hint_does_not_compile')]
    assert len(invalid)==1 and 'cl_images_check_value' in observed[invalid[0]]
    exercised['cl_images_check_value']=(unit_binary,invalid[0])
    stage['binding_calls']=observed
    stage['skipped_entries']=refused={}
    trace=work/'skip.abi'
    runner=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())] if sys.platform.startswith('linux') else []
    for name,(binary,case) in sorted(exercised.items()):
        trace.write_text('')
        cmd=runner+[binary,'--include-ignored','--exact',case]
        p=subprocess.run(cmd,cwd=work/'checkout/web',capture_output=True,timeout=90,
           env=dict(env,IMAGE_SKIP=name,IMAGE_ABI_TRACE=str(trace)))
        actual=entries(trace)
        assert name in actual[case,'skip'] and name not in actual[case,'call'],(case,name)
        try: guard(set(observed[case]),actual[case,'call'])
        except AssertionError: refused[name]=dict(case=case,exit=p.returncode)
        else: raise AssertionError(name+' survived bypass')
    print('Skipped K bindings rejected',len(refused),flush=True)
    guard(required,set(refused))
