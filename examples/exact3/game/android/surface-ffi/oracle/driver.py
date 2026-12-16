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
    run('rustc','--edition=2021','-O','-Aexplicit_builtin_cfgs_in_flags','--cfg','target_os="android"','host.rs','-L','.','-lstatic=port','-o','adapter')
    run('./adapter')
    assert (work/'vectors.lsrk').read_bytes()==saved.read_bytes()
    e['android']='Mock NDK only'
    e['adapter_traces']=saved.read_text().count('pub fn test_open_')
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
