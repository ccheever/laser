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

def link():
    shutil.copy(work/'native/port.rs',crate/'port.rs')
    shutil.copy(work/'libport.a',crate/'libport.a')
    (crate/'build.rs').write_text("""fn main(){
        println!("cargo:rustc-link-search=native={}",std::env::current_dir().unwrap().display());
        println!("cargo:rustc-link-lib=static=port");
    }""")
def install():
    link()
    exec((oracle/'adapter/install.py').read_text(),globals())
    lib.write_text(lib.read_text().replace('#![forbid(unsafe_code)]','#![deny(unsafe_code)]')+
        '\n#[allow(unsafe_code)] pub mod k {include!("../port.rs");}\n')

def integrated():
    differential()
    args=['--no-fail-fast']
    dep=(oracle/'dependent').read_text().strip()
    if dep: args+=['-p',dep]
    stock=cargo(*args,baseline=True)
    control=held()
    install()
    candidate=cargo(*args,baseline=True)
    sample=held()
    assert sample==control and sample.strip()
    e["held"]=sample.strip()
    e['adapter']=dict(reference=stock['passed'],passed=candidate['passed'],dependent=dep or None,failed=candidate['failed'])
    assert candidate['passed'] and candidate['passed']==stock['passed'] and sorted(stock['failures'])==sorted(candidate['failures'])
    exec((oracle/'adapter/skip.py').read_text(),globals())
    if stock['exit']: e['blocked']='stock and adapter test failures'
def bench():
    src=(oracle/'bench.rs').read_text()
    for file,start,end in re.findall(r'// extract (\S+) \|(.*)\|(.*)',src):
        body=(reference/file).read_text()
        pos=body.index(start)
        src=src.replace('// extract '+file+' |'+start+'|'+end,body[pos:body.index(end,pos)])
    (work/'bench.rs').write_text(src.replace('self.channels','channels'))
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
def harvest():
    prepare()
    # Execute the exact interleave loop on controlled player buffers as
    # well as running the full callback through the original crate tests.
    text=(reference/'src/handoff.rs').read_text()
    loop=text[text.index('        for (f, frame)'):text.index('        let refused =')]
    (lib.parent/'mix.rs').write_text('''fn mix(planar:&[f32],out:&mut [f32],channels:usize,k:usize,silent:bool,swapped:bool){
        let (left,right)=planar.split_at(out.len()/channels*k);
''' + loop.replace('self.channels','channels')+'}')
    shutil.copy(oracle/'harvest.rs',lib.parent/'harvest.rs')
    lib.write_text(lib.read_text()+'\n#[cfg(test)] mod harvest;\n')
    assert cargo('--lib','harvest::vectors')['passed']==1
    shutil.copyfile(reference/'src/lib.rs',lib)
def differential():
    shutil.copy(oracle/'generated.rs',lib.parent/'generated.rs')
    original=lib.read_text()
    lib.write_text(original.replace('#![forbid(unsafe_code)]','#![deny(unsafe_code)]')+
        '\n#[cfg(test)] mod generated;\n#[allow(unsafe_code)] mod k {include!("../port.rs");}\n')
    link()
    assert cargo('--lib','generated::generated_')['passed']==1
    e['generated_cases']=int(re.search(r'0\.\.([0-9_]+)',(oracle/'generated.rs').read_text())[1])
    lib.write_text(original)
    (crate/'build.rs').unlink()
def held():
    return run('cargo','run','--offline','--locked','-p',package,'--example','sounding','--','--held','--ticks','600','--hash',cwd=game)
