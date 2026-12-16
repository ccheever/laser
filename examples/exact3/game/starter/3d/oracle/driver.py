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
    text=lib.read_text()
    assets=text[text.index("    let terrain ="):text.index("    solids\n}")]
    (lib.parent/"catalog.rs").write_text((oracle/"catalog.rs").read_text()+"\nfn register(solids:&mut Catalog){"+assets.replace("Shape::","Model::")+"}")
    body=text[text.index("            let lighting = mood.lighting();"):text.index("        });\n\n        present.each")]
    (lib.parent/"trace.rs").write_text((oracle/"trace.rs").read_text()+"\nfn record(out:&mut Trace,mood:Mood){"+body.replace("lighting.present_with_atmosphere(out);","")+"}")
    height=text[text.index("        let r2 ="):text.index("    });",text.index("        let r2 ="))]
    (lib.parent/"height.rs").write_text("fn height(x:f32,z:f32)->f32{"+height+"}")
    shutil.copy(oracle/'harvest.rs',lib.parent/'harvest.rs')
    lib.write_text(lib.read_text()+'\n#[cfg(test)] mod harvest;\n')
    assert cargo('--lib','harvest::vectors')['passed']==1
    shutil.copyfile(reference/'src/lib.rs',lib)
    differential(text)

def differential(text):
    shutil.copy(oracle/'zeros.rs',work)
    run('rustc','--edition=2021','-O','zeros.rs','-L','.','-lstatic=port','-o','zeros')
    e['zero_pairs']=int(run('./zeros'))
    assert e['zero_pairs']==4
    link()
    glow=text[text.index('            let glow_unit'):text.index('            // Fixed scenery')]
    (lib.parent/'glow.rs').write_text('fn reference_glow(mood:Mood,exposure:f32)->[f32;6]{'+glow.replace('lighting.exposure','exposure')+'[lantern_glow[0],lantern_glow[1],lantern_glow[2],window_glow[0],glow_unit*lamp_gain,glow_unit]}')
    shutil.copy(oracle/'generated.rs',lib.parent/'generated.rs')
    lib.write_text(text.replace('#![forbid(unsafe_code)]','#![deny(unsafe_code)]')+'\n#[cfg(test)] mod generated;\n#[allow(unsafe_code)] mod k {include!("../port.rs");}\n')
    for case in ('turn','float'): (work/(case+'-count')).unlink(missing_ok=True)
    assert cargo('--lib','generated::generated_')['passed']==2
    e['generated_cases']={case:int((work/(case+'-count')).read_text()) for case in ('turn','float')}
    lib.write_text(text)
    (crate/'build.rs').unlink()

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
    args=['--no-fail-fast']
    dep=(oracle/'dependent').read_text().strip()
    if dep: args+=['-p',dep]
    stock=cargo(*args,baseline=True)
    control=launchers()
    install()
    from entries import verify_entries
    e['source_controls']=verify_entries(oracle,crate,reference,game,package)
    observe()
    candidate=cargo(*args,baseline=True)
    e["launchers"]=launchers()
    assert e["launchers"]==control
    require_calls('ct_turn ct_draw ct_rover_draw ct_scene ct_emission ct_glow ct_setup ct_shape ct_material ct_launch ct_registration ct_camera ct_view ct_height')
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
def launchers():
    def invoke(*args):
        return run('cargo','run','--offline','--locked','-p',package,*args,cwd=game)
    path=work/'drive.bin'
    invoke('--example','drive','--','write',path)
    results=[invoke('--example','drive','--','run',path),invoke('--example','schema'),invoke('--bin',package,'--','--held','--ticks','60','--hash')]
    assert all(r.strip() for r in results)
    return [hashlib.sha256(r.encode()).hexdigest() for r in results]
