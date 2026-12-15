"""Install forwarding bodies only in the private build tree."""
import os, shutil, re
from pathlib import Path as P

def replace(text, start, end, replacement):
    i=text.index(start)
    j=text.index(end,i)
    return text[:i]+replacement+text[j:]

def overlay(root,work):
    stage=work/'overlay'
    game=stage/'game'
    # Keep relative fixture imports and every original test, including cfg tests.
    shutil.copytree(root/'game',game,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    for dep in root.iterdir():
        if dep.name not in ('game','.git','target'):
            (stage/dep.name).symlink_to(dep.resolve(),target_is_directory=dep.is_dir())
    native=game/'native'
    src=native/'src'
    # Embed generated bindings in a separate dependency. The consumer forbids unsafe.
    shim=game/'gn'
    shim.mkdir()
    (shim/'Cargo.toml').write_text('[package]\nname="gn"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    bindings=(work/'abi/native.rs').read_text()
    def probe(m):
        return m[0]+"""
    static HIT: std::sync::Once=std::sync::Once::new();
    HIT.call_once(|| if let Some(dir)=std::env::var_os("GN_TRACE"){
        std::fs::write(std::path::Path::new(&dir).join("%s"),b"").unwrap();
    });
""" % m[1]
    traced,n=re.subn(r'(?m)^pub fn (gn_\w+)\([^{}]+\{',probe,bindings)
    assert n>10
    (shim/'lib.rs').write_text(traced)
    (shim/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}", std::env::var("GN_LIB").unwrap());println!("cargo:rustc-link-lib=static=gn");}\n')
    os.environ['GN_LIB']=str(work)
    with (native/'Cargo.toml').open('a') as f: f.write('\n[dependencies.gn]\npath="../gn"\n')
    lock=game/'Cargo.lock'
    s=lock.read_text()
    i=s.index('dependencies = [',s.index('name = "exact-game-native"'))+len('dependencies = [')
    s=s[:i]+'\n "gn",'+s[i:]+'\n[[package]]\nname = "gn"\nversion = "0.0.0"\n'
    lock.write_text(s)
    held=src/'held.rs'
    adapter=P('oracle/adapter/held.rs').read_text()
    s=replace(held.read_text(),'pub(crate) fn envelope(', 'fn hash(',adapter.split('pub fn frame_metrics')[0])
    s=replace(s,'pub fn frame_metrics(', 'pub fn write(',adapter[adapter.index('pub fn frame_metrics'):])
    held.write_text(s)
    install(src)
    return game

def install(src):
    def body(file,start,end,implementation):
        path=src/file
        path.write_text(replace(path.read_text(),start,end,implementation+'\n'))
    body('world.rs','const NANOS_PER_SECOND:', '/// The one view',P('oracle/adapter/pacing.rs').read_text())
    body('window.rs','    let refresh = refresh.filter', '\n}', '''    match gn::gn_side_period(refresh.unwrap_or_default()).unwrap() {
        0 => None, n => Some(Duration::from_nanos(n))
    }''')
    body('metal.rs','    last.is_none_or(|at| now.', '\n}', '''    gn::gn_metal_restart(last.is_some(),now.saturating_duration_since(last.unwrap_or(now)).as_secs()).unwrap()''')
    body('durable.rs','    fn stopped(', '    fn record(', '')
    body('durable.rs','    pub(crate) fn replace(', '\n}', P('oracle/adapter/writer.rs').read_text())
    body('durable.rs','    match error.raw_os_error() {','\n}', '''    match gn::gn_os_error(error.raw_os_error().unwrap_or(0)).unwrap() {
        2 => Refusal::Quota{size}, _=>Refusal::Unavailable,
    }''')
    body('lib.rs','    pub fn parse(', '    /// Whether the run',P('oracle/adapter/command.rs').read_text())
    with (src/'lib.rs').open('a') as p:
        p.write(P('oracle/adapter/seeds.rs').read_text())
    names=P('oracle/adapter/names.rs').read_text()
    path,other=names.split('pub fn default_store')
    start,reload=other.split('fn encode_hex')
    body('durable.rs','fn file_name(', 'fn create_durable(',path)
    body('start.rs','pub fn default_store(', '/// A session with no world','pub fn default_store'+start)
    body('start.rs','let coded = error.as_bytes()', 'let reason =', 'let coded = gn::gn_start_coded(error.as_bytes()).unwrap();')
    body('reload.rs','fn encode_hex(', '/// Extracts a string','fn encode_hex'+reload)
    body('reload.rs','if line.len() > MAX_LINE_BYTES {','            let _ = writeln!', 'if !gn::gn_reload_limit(line.len() as u64).unwrap() {')
    body('window/pointer.rs','    pub fn take(window: W)', '#[cfg(test)]',P('oracle/adapter/pointer.rs').read_text())
    body('window.rs','        let before = self.state.2;', '        #[cfg(all(test, debug_assertions))]', '''        let mut dst=[0;2];
        let send=gn::gn_button(self.state.2,self.contact,button as u32,down,captured,&mut dst).unwrap();
        self.state.2=dst[0];
        self.contact=dst[1]!=0;
        match send {
            0=>return,
            1=>{},
            2=>self.forward(Event::Pointer(at,Phase::Down)),
            3=>self.forward(Event::Pointer(at,Phase::Up)),
            _=>unreachable!(),
        }''')
    body('world.rs','    fn observe(', '    /// Runs turns',P('oracle/adapter/turn.rs').read_text())
    body('display.rs','    let bgra = format ==','\n}', '''    let bgra=format==exact_gpu_device::Format::Bgra8Unorm;
    let at=match gn::gn_display_same(target,window,bgra).unwrap(){
        0=>return Ok(()),
        u32::MAX=>None,
        n=>Some(n-1)
    };
    Err(format!("the window's texture is not the picture ({} bytes against {}; first differing pixel {at:?}); fix: the blit",window.len(),target.len()))''')
    body('display.rs','            committed && (got[0]', '\n        };', '''            match gn::gn_display_poll(committed,reads,got[0].is_some(),armed,got[1].is_some()).unwrap(){
                0=>false,1=>true,2=>!shown(d),_=>unreachable!()
            }''')
    body('display.rs','        match self.device.restore(physical)', '\n    }', '''        let restored=self.device.restore(physical);
        match gn::gn_recover(tries,gives_up,restored.is_ok()).unwrap() {
            0=>{self.lost=(false,false,0);Ok(Shown::Lost(self.device.generation()))}
            4=>Err(format!("the device was not recovered: {}; fix: restart the game",restored.unwrap_err())),
            next=>{
                eprintln!("the device was not recovered ({}); it is tried again",restored.unwrap_err());
                self.lost=(true,true,next);
                Ok(Shown::Again)
            }
        }''')
    body('vulkan/screen.rs','        if loss.replacements >= 3','\n    }','''        let elapsed=|at|u64::try_from(now.duration_since(at).as_nanos()).unwrap_or(u64::MAX);
        match gn::gn_vulkan_due(loss.replacements.into(),elapsed(loss.since),elapsed(loss.last_try)).unwrap(){
            2=>Err(SURFACE_LOSS.into()),n=>Ok(n==1)
        }''')
    body('lib.rs','        !self.held || self.window', '\n    }', '''        gn::gn_displays(self.held,self.window,self.screenshot.is_some(),self.report.is_some()).unwrap()''')
    body('chosen.rs','    if !bundle {','        let line = format!', '''    if gn::gn_choice(bundle,false,false).unwrap()==0 {''')
    body('chosen.rs','    match native() {','\n}', '''    let result=native();
    match gn::gn_choice(bundle,true,result.is_ok()).unwrap(){
        2=>{
            let (screen,made)=result.unwrap();
            (Some(made),format!("the host runs on the {NAME} screen ({screen})"))
        }
        3=>(None,stay(result.err().unwrap())),
        _=>unreachable!(),
    }''')
    body('window/both.rs','        match (&mut $both.native', '\n    };', '''        match gn::gn_target($both.native.is_some(),$both.wgpu.is_some()).unwrap() {
            1=>{let $app=$both.native.as_mut().unwrap(); $given},
            2=>{let $app=$both.wgpu.as_mut().unwrap(); $given},
            _=>{}
        }''')
    body('shelf.rs','    let mut content', '/// A host that hands',P('oracle/adapter/shelf.rs').read_text())
    body('shelf.rs','        for p in rows.chunks_exact_mut', '        exact_game_2d::write_rows','        gn::gn_premultiply(&mut rows).unwrap();')
    body('held.rs','fn line(words:', 'const KEPT:',P('oracle/adapter/script.rs').read_text())
