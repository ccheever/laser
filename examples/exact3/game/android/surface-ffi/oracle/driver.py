def compile_oracle():
    if (work/"reference").is_symlink(): (work/"reference").unlink()
    (work/"reference").symlink_to(reference/"src")
    shutil.copy(oracle/"host.rs",work)
    shutil.copy(oracle/"mock.rs",work)
    run('ar','rcs','libaaudio.a')
    run('rustc','--edition=2021','-O','-Aexplicit_builtin_cfgs_in_flags','--cfg','target_os="android"','host.rs','-L','.','-lstatic=port','-o','probe')
def harvest():
    compile_oracle()
    e['property_inputs']=int(run('./probe'))
def integrated():
    exec((oracle/'adapter/install.py').read_text(),globals())
    host=work/'host.rs'
    host.write_text(host.read_text().replace('reference/lib.rs','candidate/lib.rs'))
    run('rustc','--edition=2021','-O','-Aexplicit_builtin_cfgs_in_flags','--cfg','candidate','--cfg','target_os="android"','host.rs','-L','.','-lstatic=port','-o','adapter')
    control=(work/'bridge').read_text().splitlines()
    original=(work/'streams').read_text().splitlines()
    observe()
    run('./adapter')
    require_calls('as_query as_sdk as_bridge as_config as_drive as_control as_notify as_error as_pull as_wake')
    effects=(work/'bridge').read_text().splitlines()
    assert len(control)==len(effects)>0
    for a,b in zip(control,effects): assert a==b,(a,b)
    e['bridge_cases']=len(effects)
    # Three advances per window and two per JNI registration.
    assert e['call_counts']['as_bridge']==5*len(effects)
    for entry in ['as_query','as_sdk']:
        assert e['call_counts'][entry]==e['property_inputs']
    got=(work/'streams').read_text().splitlines()
    assert len(original)==len(got)
    for a,b in zip(original,got): assert a==b,(a,b)
    e['generated_streams']=len(got)
    assert (work/'vectors.lsrk').read_bytes()==saved.read_bytes()
    e['android']='Mock NDK only'
    e['adapter_traces']=saved.read_text().count('pub fn test_open_')
    exec((oracle/"challenge.py").read_text(),globals())
    challenge_returns()
    from entries import verify_entries
    e['source_controls']=verify_entries(oracle,work/'candidate',reference/'src',work)
    # Return the correct Rust answer while bypassing a K call. Exact
    # traces alone cannot detect this. Require the missing ABI witness.
    audio=work/'candidate/aaudio.rs'
    audio.write_text(audio.read_text().replace("crate::k::as_control(rc).unwrap()","rc == AAUDIO_OK"))
    shutil.copy(reference/'src/lib.rs',work/'candidate/lib.rs')
    run('rustc','--edition=2021','-O','-Aexplicit_builtin_cfgs_in_flags','--cfg','candidate','--cfg','target_os="android"','host.rs','-L','.','-lstatic=port','-o','skip')
    observe()
    run('./skip')
    assert (work/'streams').read_text().splitlines()==original
    seen={line.split()[0] for line in Path(env.pop('PORT_WITNESS')).read_text().splitlines()}
    assert 'as_control' not in seen and 'as_drive' in seen
    assert (work/'bridge').read_text().splitlines()==control
    bypass={'as_control','as_sdk','as_query','as_bridge'}
    assert not seen.intersection(bypass)
    e['bypass_detected']=sorted(bypass)
def bench():
    src=(oracle/'bench.rs').read_text()
    for file,start,end in re.findall(r'// extract (\S+) \|(.*)\|(.*)',src):
        body=(reference/file).read_text()
        pos=body.index(start)
        src=src.replace('// extract '+file+' |'+start+'|'+end,body[pos:body.index(end,pos)])
    (work/'bench.rs').write_text(src)
    run('rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=port','-o','bench')
    pairs=[]
    for i in range(7):
        pair={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            with tempfile.TemporaryFile(dir=work) as f:
                with subprocess.Popen(['./bench',arm],stdout=f,cwd=work) as child:
                    _,status,u=os.wait4(child.pid,0)
                    child.returncode=os.waitstatus_to_exitcode(status)
                    assert child.returncode==0
                f.seek(0)
                ns,checksum=map(int,f.read().split())
                pair[arm]=dict(ns=ns,checksum=checksum,maxrss=u.ru_maxrss)
        assert pair['rust']['checksum']==pair['k']['checksum']
        pairs.append(pair)
        print(pair)
    (root/'baseline.json').write_text(json.dumps(dict(host=e['host'],compiler=e['compiler'],rustc=e['rustc'],workload=src.splitlines()[0],pairs=pairs),indent=2)+'\n')
