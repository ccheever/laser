"""Prove both the answer and the actual call, even if a stub gives the expected answer."""
from work import *
from live import adapter_names

# Rust-side results consumed by later checks in the single-input witness.
# The scalar answer is taken directly from each Rust assertion below.
writes={
    'la_layout_job_record_observation':'row[13]=some;',
    'la_obs_put':'t[..8].copy_from_slice(&[4,0,8,1,0,key,value,0]);',
    'la_obs_window':'best[3]=1;',
    'la_saved_view':'dst[0]=u64::MAX;',
    'la_obs_saved_change':'''index.copy_from_slice(&[4,0,8,1,0,7,1,0]);
       image.copy_from_slice(&[1,0,7,1,8,9,u64::MAX,0,0]);''',
    'la_obs_saved_read':'reply.copy_from_slice(&[8,9,u64::MAX,0,0]);',
    'la_obs_overlay_view':'keys[0]=u32::MAX as u64;',
    'la_obs_begin':'c.copy_from_slice(&[0,0,some,0,some,0,256,u64::MAX,0]);',
    'la_obs_poll':'c[5]=some;',
}

def bypass():
    text=(OUT/'observe.rs').read_text()
    driver=Path('oracle/bypass.rs').read_text()
    names=adapter_names()|{'la_obs_overlay_view','la_obs_find','la_obs_erase','la_obs_range'}
    assert names and names==set(re.findall(r'\b(la_\w+)\(',driver))
    checks=[]
    for i,name in enumerate(sorted(names)):
        case=next(l for l in driver.splitlines() if name+'(' in l)
        answer='true'
        if 'assert_eq!' in case:answer=case.split('.unwrap(),')[1].split(');')[0]
        if '.unwrap()>0' in case:answer='1'
        if answer=='some':answer='1u64<<32'
        pattern=r'^pub fn '+name+r'\(.*\) -> Result<.*> \{$'
        early='''
    if std::env::args().nth(1).as_deref()==Some("NAME") {
        if std::env::args().nth(2).is_some() {
            WRITES
            return Ok(ANSWER);
        }
        eprintln!("bypassed NAME");
        return Ok(Default::default());
    }
'''.replace('NAME',name).replace('WRITES',writes.get(name,'').replace('some','(1u64<<32)')).replace('ANSWER',answer)
        text,n=re.subn(pattern,lambda m:m[0]+early,text,flags=re.M)
        assert n==1,name
        at=text.index('    Ok(out_ret)',text.index('pub fn '+name+'('))
        text=text[:at]+f'    crate::HITS[{i}].store(true,std::sync::atomic::Ordering::Relaxed);\n'+text[at:]
        checks.append(f'assert!(HITS[{i}].load(std::sync::atomic::Ordering::Relaxed),"missing call {name}");')
    text+=f'\nstatic HITS:[std::sync::atomic::AtomicBool;{len(names)}]=[const {{std::sync::atomic::AtomicBool::new(false)}};{len(names)}];\n'
    (OUT/'bypass.rs').write_text(text+driver.rstrip()[:-1]+'\n'+'\n'.join(checks)+'\n}\n')
    run('rustc','--edition=2024','bypass.rs',f'-Lnative={OUT}','-lstatic=observe','-o','bypass')
    run(OUT/'bypass')
    for name in sorted(names):
        proc=subprocess.run([OUT/'bypass',name],cwd=OUT,capture_output=True,text=True)
        assert proc.returncode and 'bypassed '+name in proc.stderr and 'assertion' in proc.stderr,(name,proc.stderr)
        same=subprocess.run([OUT/'bypass',name,'expected'],cwd=OUT,capture_output=True,text=True)
        assert same.returncode and 'missing call '+name in same.stderr,(name,same.stderr)
    print('Rust binding bypasses rejected per mode',len(names),flush=True)
    return sorted(names)
