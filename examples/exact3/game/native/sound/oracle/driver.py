import fcntl
env['RUST_TEST_THREADS']='1'
e['rust_test_threads']=int(env['RUST_TEST_THREADS'])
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
    shutil.copy(oracle/'constants.rs',work)
    run('rustc','--edition=2021','constants.rs','-L','.','-lstatic=port','-o','constants')
    (crate/'title.txt').write_text(run('./constants'))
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
    turns=turn_trace()
    ordering=ring_trace()
    install()
    from entries import verify_entries
    e['source_controls']=verify_entries(oracle,crate,reference,game,package)
    observe()
    candidate=cargo(*args,baseline=True)
    sample=held()
    compare_turns(turns)
    compare_ring(ordering)
    platforms()
    assert sample==control and sample.strip()
    e["held"]=sample.strip()
    require_calls('ns_page ns_push ns_pop ns_claim ns_publish ns_receive ns_advance ns_notice ns_complete ns_worker ns_loss ns_platform ns_builder ns_platform_error ns_launch ns_block ns_progress ns_mix ns_planes ns_record ns_call ns_commands ns_sent ns_silenced ns_finish')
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
    shutil.copy(oracle/'adapter/fifo.rs',lib.parent/'fifo.rs')
    shutil.copy(oracle/'adapter/loans.rs',lib.parent/'loans.rs')
    shutil.copy(oracle/'generated.rs',lib.parent/'generated.rs')
    original=lib.read_text()
    lib.write_text(original.replace('#![forbid(unsafe_code)]','#![deny(unsafe_code)]')+
        '\n#[cfg(test)] mod generated;\n#[allow(unsafe_code)] mod k {include!("../port.rs");}\n')
    link()
    for case in ('header','queue','mix','numbers'): (work/(case+'-count')).unlink(missing_ok=True)
    assert cargo('--lib','generated::generated_')['passed']==4
    e['generated_cases']={case:int((work/(case+'-count')).read_text()) for case in ('header','queue','mix','numbers')}
    lib.write_text(original)
    (crate/'build.rs').unlink()
def held():
    return run('cargo','run','--offline','--locked','-p',package,'--example','sounding','--','--held','--ticks','600','--hash',cwd=game)

def turn_trace():
    trace=work/'turns.trace'
    trace.unlink(missing_ok=True)
    file=crate/'tests/turn_trace.rs'
    shutil.copy(oracle/file.name,file)
    (work/'loss-count').unlink(missing_ok=True)
    assert cargo('--test','turn_trace')['passed']==2
    count=int((work/'loss-count').read_text())
    assert e.setdefault('generated_cases',{}).setdefault('loss',count)==count
    file.unlink()
    return trace.read_text().splitlines()
def compare_turns(control):
    observed=turn_trace()
    assert len(control)==len(observed)>0
    for a,b in zip(control,observed): assert a==b,(a,b)
    e['generated_cases']['turns']=len(control)

def platforms():
    template=(oracle/'platform.rs').read_text()
    bodies=[]
    for name,file in [('stock',reference/'src/system.rs'),('candidate',lib.parent/'system.rs')]:
        src=file.read_text()
        body=src[src.index('    fn start(',src.index('impl Platform for Cpal')):src.index('    fn pause(',src.index('impl Platform for Cpal'))]
        bodies.append(body.replace('fn start(&mut self, ',f'fn {name}('))
        if name=='stock': bodies.append(re.search('const FIX: .*',src)[0])
    bodies.append((oracle/'adapter/platform.rs').read_text())
    (work/'platform.rs').write_text(template.replace('// METHODS','\n'.join(bodies)))
    run('rustc','--edition=2021','-O','platform.rs','-L','.','-lstatic=port','-o','platform')
    e.setdefault('generated_cases',{})['platform']=int(run('./platform'))

def ring_trace():
    trace=work/'ring.trace'
    trace.unlink(missing_ok=True)
    file=crate/'tests/ring_trace.rs'
    shutil.copy(oracle/file.name,file)
    assert cargo('--test','ring_trace')['passed']==1
    file.unlink()
    return trace.read_text().splitlines()
def compare_ring(control):
    observed=ring_trace()
    assert len(control)==len(observed)>0
    for a,b in zip(control,observed): assert a==b,(a,b)
    e.setdefault('generated_cases',{})['ring']=len(control)
