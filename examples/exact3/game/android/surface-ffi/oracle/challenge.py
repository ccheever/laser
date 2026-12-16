def challenge_returns():
    installed='\n'.join(p.read_text() for p in (work/'candidate').glob('*.rs'))
    entries=sorted(set(re.findall(r'crate::k::(as_\w+)\(',installed)))
    edits={
        'as_sdk':'out_ret ^= 1;',
        'as_query':'name[19]=b\'K\';',
        'as_bridge':'if registration && out_ret==4 {job.result ^= 1;}',
        'as_config':'out_ret ^= 1;',
        'as_drive':'if out_ret==5 {job.rate ^= 1;}',
        'as_control':'out_ret = !out_ret;',
        'as_error':'dst[0]=b\'Z\';',
        'as_notify':'out_ret=false;',
        'as_pull':'out_ret=0;',
        'as_wake':'out_ret=0;',
    }
    assert set(entries)==set(edits),(entries,edits)
    binding=(work/'native/port.rs').read_text()
    for entry in entries:
        start=binding.index('pub fn '+entry+'(')
        pos=binding.index('    Ok(out_ret)',start)
        assert '\n}' not in binding[start:pos]
        binding=binding[:pos]+f'    if std::env::var("ALTER_RETURN").as_deref()==Ok("{entry}") {{ {edits[entry]} }}\n'+binding[pos:]
    (work/'native/challenge.rs').write_text(binding)
    src=(work/'host.rs').read_text().replace('/native/port.rs','/native/challenge.rs')
    src=src[:src.index('fn main()')]+(oracle/'challenge.rs').read_text()+'\nfn main(){challenge()}\n'
    # Alternate service key in the mock returns "35" instead of "34".
    at=src.index('    assert_eq!(std::ffi::CStr::from_ptr(key)')
    src=src[:at]+'''    if std::ffi::CStr::from_ptr(key)==c"ro.build.version.sdK" {
        std::ptr::copy_nonoverlapping(b"35".as_ptr(),dst.cast(),2);
        return;
    }
'''+src[at:]
    (work/'challenge.rs').write_text(src)
    run('rustc','--edition=2021','-O','-Aexplicit_builtin_cfgs_in_flags','--cfg','target_os="android"','challenge.rs','-L','.','-lstatic=port','-o','challenge')
    refused=[]
    for entry in entries:
        assert run('./challenge',entry).strip()=='stock',entry
        env['ALTER_RETURN']=entry
        assert run('./challenge',entry).strip()=='changed',f'{entry}: changed K result did not reach caller'
        env['MASK_RETURN']='1'
        assert run('./challenge',entry).strip()=='stock',entry
        del env['MASK_RETURN'],env['ALTER_RETURN']
        refused.append(entry)
    e['return_controls']=dict(entries=len(entries),refused=len(refused),names=refused)
