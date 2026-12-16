import fcntl
game=work.parent/'game'
crate=game/rel
lib=crate/'src/lib.rs'
lock=open(work.parent/'workspace.lock','a')
def prepare():
    fcntl.flock(lock,fcntl.LOCK_EX)
    # Only the game directory is writable. Other workspace members stay read-only.
    for name in ['gpu','android','apple','rust-toolchain.toml','package.json']:
        p=game.parent/name
        if p.is_symlink(): p.unlink()
        if (tree/name).exists(): p.symlink_to(tree/name)
    if game.exists(): shutil.rmtree(game)
    shutil.copytree(tree/'game',game,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    # ALSA's pre-generated FFI requires the installed shared library only.
    if sys.platform.startswith('linux') and subprocess.call(['pkg-config','--exists','alsa']):
        import ctypes
        alsa=ctypes.CDLL('libasound.so.2')
        alsa.snd_asoundlib_version.restype=ctypes.c_char_p
        version=alsa.snd_asoundlib_version().decode()
        directory=work.parent/'alsa'
        directory.mkdir(exist_ok=True)
        path=next(line.split()[-1] for line in Path('/proc/self/maps').read_text().splitlines() if '/libasound.so.' in line)
        link=directory/'libasound.so'
        if not link.exists(): link.symlink_to(path)
        (directory/'alsa.pc').write_text(f'Name: alsa\nDescription: system runtime\nVersion: {version}\nLibs: -L{directory} -lasound\n')
        env['PKG_CONFIG_PATH']=str(directory)
        e['alsa_runtime']=version
    lib.touch()

def cargo(*args,**kw):
    run('cargo','test','--offline','--locked','-p',package,*args,cwd=game,**kw)
    return e['commands'][-1]

def harvest():
    prepare()
    shutil.copy(oracle/'harvest.rs',lib.parent/'harvest.rs')
    lib.write_text(lib.read_text()+'\n#[cfg(test)] mod harvest;\n')
    assert cargo('--lib','harvest::vectors')['passed']==1
    shutil.copyfile(reference/'src/lib.rs',lib)

def link():
    shutil.copy(work/'native/port.rs',crate/'port.rs')
    shutil.copy(work/'libport.a',crate/'libport.a')
    (crate/'build.rs').write_text("""fn main(){
        println!("cargo:rustc-link-search=native={}",std::env::current_dir().unwrap().display());
        println!("cargo:rustc-link-lib=static=port");
    }""")
def install():
    link()
    shutil.copy(oracle/'constants.rs',work)
    run('rustc','--edition=2021','constants.rs','-L','.','-lstatic=port','-o','constants')
    lib.write_text(lib.read_text()+'\n'+run('./constants'))
    exec((oracle/'adapter/install.py').read_text(),globals())
    lib.write_text(lib.read_text().replace('#![forbid(unsafe_code)]','#![deny(unsafe_code)]')+
        '\n#[allow(unsafe_code)] pub mod k {include!("../port.rs");}\n')

def integrated():
    differential()
    args=['--no-fail-fast']
    dep=(oracle/'dependent').read_text().strip()
    if dep: args+=['-p',dep]
    stock=cargo(*args,baseline=True)
    install()
    from entries import verify_entries
    e['source_controls']=verify_entries(oracle,crate,reference,game,package)
    observe()
    control=(work/'long-results').read_bytes()
    (work/'long-results').unlink()
    original=lib.read_text()
    lib.write_text(original+'\n#[cfg(test)] mod harvest;\n')
    assert cargo('--lib','harvest::vectors')['passed']==1
    assert (work/'vectors.lsrk').read_bytes()==saved.read_bytes()
    assert control and (work/'long-results').read_bytes()==control
    e['large_fields_sha256']=hashlib.sha256(control).hexdigest()
    require_calls('gb_chunked gb_chunk gb_parse gb_meta gb_none')
    e['harvest_calls']=e.pop('adapter_calls')
    lib.write_text(original)
    observe()
    candidate=cargo(*args,baseline=True)
    require_calls('gb_growth gb_intern gb_project gb_next_layout gb_lookup gb_bind gb_capture gb_finalize gb_range gb_declare')
    e['adapter']=dict(reference=stock['passed'],passed=candidate['passed'],dependent=dep or None,failed=candidate['failed'])
    for arm in [stock,candidate]:
        assert arm['passed'] and arm['failed']==len(arm['failures'])
        assert arm['exit']==(101 if arm['failed'] else 0), arm
    assert all(stock[key]==candidate[key] for key in ('passed','failed','ignored'))
    assert sorted(stock['failures'])==sorted(candidate['failures'])
    if stock['failed']:
        e['stock_failures']=sorted(stock['failures'])
        print('Matching stock failures remain:', e['stock_failures'])
    exec((oracle/'adapter/skip.py').read_text(),globals())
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
def differential():
    shutil.copy(oracle/'generated.rs',lib.parent/'generated.rs')
    original=lib.read_text()
    lib.write_text(original.replace('#![forbid(unsafe_code)]','#![deny(unsafe_code)]')+
        '\n#[cfg(test)] mod generated;\n#[allow(unsafe_code)] mod k {include!("../port.rs");}\n')
    link()
    for case in ('name','wire','catalog','meta'): (work/(case+'-count')).unlink(missing_ok=True)
    assert cargo('--lib','generated::generated_')['passed']==5
    e['generated_cases']={case:int((work/(case+'-count')).read_text()) for case in ('name','wire','catalog','meta')}
    lib.write_text(original)
    (crate/'build.rs').unlink()
