from pathlib import Path

def span(source,a,b):
    start=source.index(a)
    return source[start:source.index(b,start)]

def metrics(src,linked=False,bench=False):
    held=(src/'held.rs').read_text()
    impl=span(held,'#[derive(Clone, Copy, Debug, PartialEq)]\npub struct FrameMetrics','pub fn png(')
    if linked:
        impl='use exact_game_native::held::{FrameMetrics,frame_metrics};\n'
    test=span(held,'fn frame_metrics_reports_luma','\n    }\n}')+'\n}\n'
    test=test.replace('frame_metrics(', 'sample(').replace('fn frame_metrics_reports_luma_percentiles_clipping_and_halves()', 'fn fixture()')
    driver=Path('oracle/metrics.rs').read_text()
    if bench:
        return impl+driver.split('fn main()')[0]+Path('oracle/bench.rs').read_text()
    return impl+test+driver

def codecs(src,linked=False):
    held=(src/'held.rs').read_text()
    png='use exact_game_native::held::png;\n' if linked else span(held,'pub fn png(', '\n}\n')+'\n}\n'
    return span(held,'const KEPT:', 'fn hash(')+png+Path('oracle/codecs.rs').read_text()

def pacing(src):
    world=(src/'world.rs').read_text()
    window=(src/'window.rs').read_text()
    metal=(src/'metal.rs').read_text()
    return ('use std::time::{Instant,Duration};\n'+span(world,'const NANOS_PER_SECOND','/// The one view')+
        span(window,'fn period_from_millihertz','\n}')+'\n}\n'+span(metal,'const REPACE:', ';')+';\n'+
        span(metal,'fn restart_due','\n}')+'\n}\n'+Path('oracle/pacing.rs').read_text())

def writer(src):
    d=(src/'durable.rs').read_text()
    g=(src.parents[1]/'durable/src/lib.rs').read_text()
    return ('use std::{fs::{self,File,OpenOptions},io::{self,Write},path::Path};\n'
        +'#[derive(Clone,Copy,Debug,PartialEq,Eq)]\n'+span(g,'pub enum Step {','\n}')+'\n}\n'
        +'#[derive(Clone,Copy,Debug,PartialEq,Eq)]\n'+span(g,'pub enum Refusal {','\n}')+'\n}\n'
        +span(d,'const TEMP:', 'const LOCK:')+span(d,'#[derive(Clone, Copy, Debug, PartialEq, Eq)]','impl DirectoryStore {')
        +d[d.index('fn refused('):]+Path('oracle/writer.rs').read_text())

def command(src,linked=False):
    body=(src/'lib.rs').read_text()
    seeds=body.split('seeds! {')[1].split('}')[0].replace(',',' ').split()
    inputs=''.join(f'cases.push("--seed {seed}".into());\n' for seed in seeds)
    return command_code(body,linked)+Path('oracle/command.rs').read_text().replace('for text in cases {',inputs+'for text in cases {')

def command_code(body,linked=False):
    if linked: return 'use exact_game_native::Command; use std::path::PathBuf;\n'
    macro=span(body,'macro_rules! seeds', '/// What a game gives the host')
    macro=span(macro,'macro_rules! seeds','            /// The session')+'        }\n    };\n}\n'+macro[macro.index('seeds! {'):]
    parse=span(body,'#[derive(Clone, Debug, Default, PartialEq)]\npub struct Command','    /// Whether the run')+'}\n'
    return 'use std::path::PathBuf;\n'+macro+parse

def names(src):
    d=(src/'durable.rs').read_text()
    g=(src.parents[1]/'durable/src/lib.rs').read_text()
    r=(src/'reload.rs').read_text()
    start=(src/'start.rs').read_text()
    result=('use std::{ffi::OsStr,path::PathBuf};\n'+span(g,'pub const MAX_NAME:', ';')+';\n'
        +'#[derive(Debug)]\n'+span(g,'pub enum Refusal {','\n}')+'\n}\n'
        +span(g,'pub fn valid_name(', '\n}')+'\n}\n'
        +span(d,'const BLOB:', ';')+';\n'+span(d,'fn file_name(', 'fn create_durable(').replace('exact_game_durable::','')
        +span(r,'const MAX_LINE_BYTES:', ';')+';\n'+span(r,'fn encode_hex(', '/// Extracts a string')
        +'fn coded(error:&str)->bool{'+span(start,'let coded =','let reason =')+'coded}\n')
    fn=span(start,'pub fn default_store(', '\n}')+'\n}\n'
    for platform in ('mac','linux','other'):
        body=fn.replace('default_store(',platform+'(').replace('exact_game_durable::','').replace('e.to_string()', 'format!("{e:?}")')
        for system,tag in [('macos','mac'),('linux','linux')]:
            body=body.replace('target_os = "'+system+'"','all()' if tag==platform else 'any()')
        result+=body
    return result+Path('oracle/names.rs').read_text()


def command_stress(src):
    code=command_code((src/'lib.rs').read_text())
    module=code[:code.index('    pub fn parse(')]+Path('oracle/adapter/command.rs').read_text()+'}\n'
    return (code+'mod adapted { use native as gn;\n'+module+Path('oracle/adapter/seeds.rs').read_text()+'}\n'
            +Path('oracle/command_stress.rs').read_text())

def pointer(src):
    window=(src/'window.rs').read_text()
    ptr=(src/'window/pointer.rs').read_text()
    buttons=span(window,'    fn cancel_contact','        #[cfg(all(test, debug_assertions))]')+'self.forward(Event::Button(button,down));\n    }'
    capture=span(ptr,'pub(super) trait Cursor','#[cfg(test)]').replace('pub(super) ','')
    capture=capture[:capture.index('impl Cursor for Arc<Window>')]+capture[capture.index('struct Grab<'):]
    capture=capture.replace(' = Arc<Window>','')
    screen=span(ptr,'    struct Screen {','    fn restores(')
    table=(src.parents[1]/'session/tests/fixtures/wheel-travel.txt').read_text()
    return Path('oracle/pointer.rs').read_text().replace('// BUTTONS',buttons).replace('// CAPTURE',capture).replace('// SCREEN',screen).replace('include_str!("wheel-travel.txt")','r#"'+table+'"#')

def turn(src):
    body=span((src/'world.rs').read_text(),'    fn observe(', '    /// Runs turns')
    return Path('oracle/turn.rs').read_text().replace('// RUST_BODY',body)

def display(src):
    d=(src/'display.rs').read_text()
    v=(src/'vulkan/screen.rs').read_text()
    c=(src/'chosen.rs').read_text()
    lib=(src/'lib.rs').read_text()
    pieces=(span(d,'fn same(', 'impl<D: Screen> Drop')+
            span(v,'const RETRY_SPACING:', '#[derive(Clone, Copy, PartialEq, Eq)]')+
            span(c,'fn stay(', '\n}')+'\n}\n'+span(c,'pub(crate) fn choose<T>', '\n}')+'\n}\n'
            +'struct Command {held:bool,window:bool,screenshot:Option<()>,report:Option<()>}\nimpl Command{'
            +span(lib,'    fn displays(', '\n}')+'\n}\n')
    return (Path('oracle/display.rs').read_text().replace('// FUNCTIONS',pieces)
        .replace('// RECOVER',span(d,'    fn recover(&mut self)', '\n}'))
        .replace('// RENEW',span(v,'    fn renewal_due(', '    fn renew('))
        .replace('// DONE',span(d,'let done = |committed','while Instant::now()').replace('&D|','&bool|')))

def shelf(src):
    s=(src/'shelf.rs').read_text()
    codec=(src.parents[1]/'data/src/codec.rs').read_text()
    writer=span(codec,'#[derive(Clone, Debug, Default)]\npub struct Writer','    pub fn clear(')+'}\n'
    return ('use std::path::Path;\n'+writer+span(s,'fn named(', '/// A host')+
            'fn transform(rows:&mut [u8]){'+span(s,'for p in rows.chunks_exact_mut','        exact_game_2d::write_rows')+'}\n'+
            Path('oracle/shelf.rs').read_text())

def script(src,linked=False):
    held=(src/'held.rs').read_text()
    code='use exact_game_native::{held::{Line,script},Event}; use exact_game_session::Pad;\n'
    if not linked:
        controls=(src.parents[1]/'input/src/control.rs').read_text()
        code=span(controls,'macro_rules! named_enum', '        /// A digital binding source').replace(', exact_game_core::Data','')+'    };\n}\n'
        code+=span(controls,'controls! {','\n}')+'\n}\n'
        code+='''use GamepadAxis as Axis;use GamepadButton as PadButton;
#[derive(Clone, Debug, PartialEq)]pub struct Player(u8);
#[derive(Clone, Copy, Debug, PartialEq)]pub enum Phase{Down,Move,Up,Cancel}
#[derive(Clone, Debug, PartialEq)]pub enum Pad{Joined(Player),Left,Button(GamepadButton,bool),Axis(GamepadAxis,f32)}
#[derive(Clone, Debug, PartialEq)]pub enum Event{Key(String,bool),Button(PointerButton,bool),Pointer([f64;2],Phase),PointerLock(bool),Motion([f64;2]),Wheel([f64;2]),Size([u32;2],f64),Focus(bool),Pad(u32,Pad)}
'''+span(held,'#[derive(Clone, Debug, PartialEq)]\npub enum Line','const KEPT:')
    import re
    tests=(src.parent/'tests/hostless.rs').read_text()
    inputs=re.findall(r'held::script\(("(?:[^"\\]|\\.)*")\)',tests)
    assert len(inputs)>=4
    return code+Path('oracle/script.rs').read_text().replace('// HOSTLESS',','.join(inputs)+',')

def store(src,linked=False):
    if linked:
        code='''use std::fs;
use exact_game_native::{DirectoryStore,DirectorySeed};
use exact_game_durable::{Refusal,Step,Store};
'''
    else:
        g=(src.parents[1]/'durable/src/lib.rs').read_text()
        d=(src/'durable.rs').read_text()
        code=('mod exact_game_durable {\n'+span(g,'pub const MAX_NAME:', ';')+';\n'
              +'#[derive(Clone,Copy,Debug,PartialEq,Eq)]\n'+span(g,'pub enum Refusal {','\n}')+'\n}\n'
              +span(g,'pub trait Store','/// Hostless storage')+'}\n'+d[d.index('use exact_game_durable'):])
    return code+Path('oracle/store.rs').read_text()

def atlas(src):
    root=src.parent/'examples/atlas'
    scene=(root/'scene.rs').read_text()
    w=(root/'window.rs').read_text()
    snippet=span(w,'let verify = check.is_some()', '        match gpu.show')
    return (span(scene,'fn background()', 'pub fn producers(')
            +'fn verify(check:Option<()>,checked:u32,edits:u32,changed:bool)->bool{struct S{pixels:bool}let size=S{pixels:changed};let initial=false;'
            +snippet+'verify}\n'+Path('oracle/atlas.rs').read_text())

def examples(src):
    root=src.parent/'examples'
    bundle=(root/'support/bundle.rs').read_text()
    wharf=(root/'wharf-metal.rs').read_text()
    sha=(src.parents[2]/'gpu/manifest/src/hash.rs').read_text()
    return (span(sha,'pub fn sha256(', '/// Versioned, little-endian')+span(bundle,'use std::path::Path;', '/// The bundle named')
            +'fn pin(manifest:&[u8],pin:Option<&str>)->Result<(),String>{\n'
            +span(wharf,'    let pin = pin.ok_or(', '/// The Metal screen').replace('exact_gpu_manifest::sha256','sha256')
            +Path('oracle/examples.rs').read_text())

def screen(src):
    m=(src/'metal.rs').read_text()
    v=(src/'vulkan.rs').read_text()
    prepare=span(m,'    fn prepare(', '\n}\n\nfn presents_window')
    admission=span(m,'pub(crate) fn unserved(', '\n}')+'\n}\n'+span(m,'fn restart_due(', '\n}')+'\n}\n'
    return (Path('oracle/screen.rs').read_text().replace('// PREPARE',prepare).replace('// ADMIT',admission)
            .replace('// MEASURED',span(v,'let measured =','let driver = driver.map_or_else')))

def restore(src):
    s=(src/'start.rs').read_text()
    return Path('oracle/restore.rs').read_text().replace('// RESTORE',span(s,'    pub(crate) fn restore(', '\n}\n\n/// The default application-data'))

def events(src):
    w=(src/'world.rs').read_text()
    s=(src/'window.rs').read_text()
    return (Path('oracle/events.rs').read_text().replace('// APPLY',span(w,'    pub fn apply(', '    /// Starts a live window'))
            .replace('// VISIBLE',span(w,'    fn visible(&self)', '\n}'))
            .replace('// STOP',span(s,'pub(crate) fn stop_ends', '\n}')+'\n}\n'))

def reload(src):
    s=(src/'reload.rs').read_text()
    return (span(s,'fn escape_json(', 'fn encode_hex(')+span(s,'fn json_str(', 'fn parse_held_list(')
            +Path('oracle/reload.rs').read_text())

def capture(src):
    s=(src/'held.rs').read_text()
    body='#[derive(Default)]\n'+span(s,'pub struct RenderWorkload {','/// The digest of a frame')
    commands=span(s,'            pass(1),','        ];').replace('EndRenderPass,','')
    return Path('oracle/capture.rs').read_text().replace('// WORK',body).replace('// FIXTURE',commands)

def publication(src):
    held=(src/'held.rs').read_text()
    data=(src.parents[1]/'data/src/codec.rs').read_text()
    return ('mod data {\n'+data[data.index('pub struct Sip<const'):]+'}\n'
        +span(held,'fn hash(bytes:', 'fn read(path:')+span(held,'const MAX_REPORT_SEEN:', 'fn json_escape(')
        +span(held,'fn json_f32(', '/// The report as JSON')
        +'fn visible(rect:[f32;4])->bool{let [l,t,r,b]=rect;let (vw,vh)=(2.,2.);'
        +span(held,'let on_screen =', '        format!(')+'on_screen}\n'
        +span(held,'fn write_capture(', '#[cfg(debug_assertions)]')+Path('oracle/publication.rs').read_text())

def text_stress(src):
    script_body=script(src).split('fn hex(b:&[u8])')[0]
    reload_body=reload(src).split('fn hex(b:&str)')[0]
    pin_body=examples(src).split('fn main(){')[0].replace('fn pin(', 'fn pin_check(')
    return (script_body+reload_body+pin_body+'mod adapted {use super::*;use native as gn;\n'
        +Path('oracle/adapter/script.rs').read_text()
        +Path('oracle/adapter/reload.rs').read_text().replace('fn json_', 'pub fn json_')+'}\n'
        +Path('oracle/text_stress.rs').read_text())

def group_stress(src):
    code=span((src/'held.rs').read_text(),'    let mut counts = BTreeMap::new();','    let join =')
    body='struct Picture<\'a> {picture:Option<&\'a [u8]>}\nfn rust_colours(bytes:&[u8])->BTreeMap<[u8;4],u64>{let drawn=Picture{picture:Some(bytes)};\n'+code+'counts}\n'
    return Path('oracle/group_stress.rs').read_text().replace('// ADAPTER',Path('oracle/adapter/groups.rs').read_text()+body)

def keys_stress(src):
    w=(src/'window.rs').read_text()
    return Path('oracle/keys_stress.rs').read_text().replace('// METHODS',span(w,'    fn key(&mut self,','    fn world(&mut self,')+span(w,'    pub fn focus(', '    /// Asks the world to close'))

def float_stress(src):
    original=span((src/'lib.rs').read_text(),'        all.sort_by(f64::total_cmp);','        println!("{name}: 5%')
    visible=span((src/'held.rs').read_text(),'        let on_screen = l.is_finite()', '        format!(')
    return pointer(src).split('fn main(){')[0]+Path('oracle/float_stress.rs').read_text().replace('// QUANTILES',original).replace('// VISIBLE',visible)

def actions_stress(src):
    s=(src/'reload.rs').read_text()
    source=span(s,'fn json_str(', 'fn json_bool(')+span(s,'fn parse_held_list(', '/// Runs the `O14`')
    adapter=Path('oracle/adapter/actions.rs').read_text().replace('fn ', 'pub(super) fn ')
    return Path('oracle/actions_stress.rs').read_text().replace('// SOURCE',source).replace('// ADAPTER',adapter)

def admission_stress(src):
    keys=(src.parents[1]/'render-core/src/keys.rs').read_text()
    sha=(src.parents[2]/'gpu/manifest/src/hash.rs').read_text()
    wharf=(src.parent/'examples/wharf-metal.rs').read_text()
    code='mod exact_game_render_core {\nuse std::collections::BTreeMap;\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct ShaderKey(pub [u8;32]);\n'
    code+=span(keys,'#[derive(Clone, Debug, PartialEq, Eq, PartialOrd','/// The pixel clear')
    code+=span(keys,'const MAGIC:', 'impl Row {')
    code+=span(keys,'#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct ShaderKeys','    /// The key of `selection`')+'}\n}\n'
    code+='mod exact_gpu_manifest {\n'+span(sha,'pub fn sha256(', '/// Versioned, little-endian')+'}\n'
    code+=span(wharf,'fn admit_bundle(', '/// The Metal screen is Apple')
    return code+Path('oracle/admission_stress.rs').read_text()
