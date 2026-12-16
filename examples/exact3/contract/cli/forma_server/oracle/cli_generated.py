from pathlib import Path
import shutil

def args_reference(rust):
    cmd=(rust/'src/forma.rs').read_text()
    srv=(rust/'src/forma_serve.rs').read_text()
    pre=cmd[cmd.index('    if args.first()'):cmd.index("    // The app's components")]
    serve=srv[srv.index('    let dir = match args'):srv.index('    let mut server =')]
    pin=cmd[cmd.index('    let mut pins = Vec::new();'):cmd.index('    let Some(tuple)')]
    # The original argument loops execute up to the first provider call.
    # Capture dispatch, channel, and exit via these local observer hooks.
    return '''
type Answer=(u32,Option<String>,Option<String>);
struct ExitCode;
impl ExitCode {
    const SUCCESS:Answer=(1,None,None);
    fn from(_:u8)->Answer { (CHANNEL.get(),None,None) }
}
thread_local! { static CHANNEL:std::cell::Cell<u32>=const { std::cell::Cell::new(0) }; }
macro_rules! println { ($($x:tt)*)=>{ CHANNEL.set(2) }; }
macro_rules! eprintln { ($($x:tt)*)=>{ CHANNEL.set(3) }; }
mod forma_import {
    pub fn plan_alone(_: &[String])->super::Answer {(6,None,None)}
    pub fn run(_: &[String])->super::Answer {(8,None,None)}
}
mod forma_import_css {pub fn run(_: &[String])->super::Answer {(7,None,None)}}
mod forma_gen {pub fn run(_: &[String])->super::Answer {(9,None,None)}}
mod forma_export {pub fn run(_: &[String])->super::Answer {(10,None,None)}}
mod forma_serve {
    use super::{Answer,PathBuf};
    struct ExitCode;
    impl ExitCode {fn from(_:u8)->Answer { (4,None,None) }}
    macro_rules! eprintln { ($($x:tt)*)=>{{}}; }
    pub fn run(args:&[String])->Answer {
'''+serve+'''
        (5,Some(dir.to_str().unwrap().to_owned()),None)
    }
}
fn reference_args(args:&[String])->Answer {
'''+pre+'''
    let tag=match verb {"check"=>11,"eval"=>12,"ir"=>13,"fmt"=>14,_=>unreachable!()};
    (tag,Some(input),rest.last().cloned())
}
fn reference_modes(modes:&str)->(Option<Vec<(&str,&str)>>,&str){
    let mut refused=String::new();
    macro_rules! eprintln { ($msg:literal)=>{{refused=format!($msg);}}; }
    struct ExitCode;
    impl ExitCode {fn from<'a>(_:u8)->(Option<Vec<(&'a str,&'a str)>>,&'a str) {(None,"")}}
    let answer=(||{
'''+pin+'''
    (Some(pins),"")
    })();
    if answer.0.is_some(){return answer}
    let raw=refused.strip_prefix("contract forma eval: \x60").unwrap().split("\x60: a mode").next().unwrap();
    (None,&modes[modes.find(raw).unwrap()..][..raw.len()])
}
fn svg_order<'a>(svgs:&Vec<(PathBuf,&'a str,Option<PathBuf>)>)->Vec<(PathBuf,&'a str,Option<PathBuf>)>{
'''+Path('oracle/adapter/svgs.rs').read_text().replace(' in &svgs {',' in svgs {')+'\n}\n'

def generated(w,rust,run,report,count):
    (w/'args_reference.rs').write_text(args_reference(rust)+observations(rust)+diagnostics_reference(rust))
    shutil.copy('oracle/adapter/path.rs',w)
    shutil.copy('oracle/cli_generated.rs',w)
    run(2,'rustc','--edition=2021','-O','cli_generated.rs','-L','.','-lstatic=server','-o','cli_generated')
    out=run(2,'./cli_generated',str(count))
    lines=out.splitlines()
    assert '\n'.join(lines[:6])+'\n'==Path('oracle/eval.txt').read_text()
    data='\n'.join(lines[6:12])+'\n'
    assert data==Path('oracle/summary.txt').read_text()
    counts={s.split()[0]:int(s.split()[1]) for s in lines[12:]}
    assert len(counts)==12 and all(n==count for n in counts.values())
    print(counts)
    report['generated'].update(counts)

def observations(rust):
    """Run the original private conditions and formatting loop with borrowed inputs."""
    text=(rust/'src/forma.rs').read_text()
    prefix=(rust/'../lower/src/params.rs').read_text().split('pub const PREFIX:',1)[1].split(';',1)[0]
    printing=text[text.index('    let tokens = folding\n'):text.index('    ExitCode::SUCCESS',text.index('    let tokens = folding\n'))]
    flags=[line.strip() for line in text[text.index('fn ir('):text.index('fn app_contract(')].splitlines()
           if line.strip().startswith('if ') and 'app.' in line]
    assert len(flags)==3
    fmt=text[text.index('    if formatted == src {'):text.index('    match std::fs::write(path, formatted)')]
    return '''
mod contract_lower {pub mod params {pub const PREFIX: '''+prefix+''';}}
struct Token<'a> {name:&'a str}
struct Folding<'a> {tokens:[Token<'a>;1], css:&'a str}
impl Folding<'_>{
    fn value(&self,_:&&str,_:())->Option<&Self>{Some(self)}
    fn css(&self)->&str {self.css}
}
fn reference_line(name:&str,css:&str)->String{
    let folding=Folding{tokens:[Token{name}],css};
    let tuple=();
    let mut line=String::new();
    macro_rules! println { ($($x:tt)*) => {{use std::fmt::Write; writeln!(&mut line,$($x)*).unwrap();}} }
'''+printing+'''
    line
}
struct Component{library:bool}
struct App {tokens:Vec<()>,library:Vec<((),(),Component)>}
fn reference_ir(tokens:bool,flags:&[u8])->u32 {
    let app=App{tokens:vec![();usize::from(tokens)],library:flags.iter().map(|f|((),(),Component{library:*f!=0})).collect()};
    let mut observed=0;
    '''+flags[0]+'''return 0;}
    '''+flags[1]+'''observed|=1;}
    '''+flags[2]+'''observed|=2;}
    observed
}
fn reference_fmt(formatted:&str,src:&str,check:bool)->u32 {
    struct ExitCode;
    impl ExitCode { const SUCCESS:u32=0; fn from(code:u32)->u32 {code} }
    macro_rules! eprintln { ($($x:tt)*)=>{{}}; }
'''+fmt+'''
    2
}
'''

def diagnostics_reference(rust):
    text=(rust/'src/forma.rs').read_text()
    profile=text[text.index('            let lines: Vec<&str>'):text.index('            if all.iter().all(profiled)')]
    counts=text[text.index('            let design = &folding.design;'):text.index('            ExitCode::SUCCESS',text.index('            let design = &folding.design;'))]
    classify=text[text.index('            let (design, other)'):text.index('            match (design.is_empty()')]
    return '''
struct AxisCount {axes:Vec<()>}
struct Summary {design:AxisCount, tokens:Vec<()>,tuples:usize}
struct Kind<'a>{kind:&'a str}
struct Entry<'a>{param:Kind<'a>}
struct PathText;
impl PathText{fn display(&self)->&str{""}}
fn reference_count(kinds:&[&str],total:usize,axes:usize,tuples:usize)->String{
    let path=PathText;
    let params=kinds.iter().map(|&kind|Entry{param:Kind{kind}}).collect::<Vec<_>>();
    let folding=Summary{tokens:vec![();total],design:AxisCount{axes:vec![();axes]},tuples};
    let mut text=String::new();
    macro_rules! println {($($x:tt)*)=>{{use std::fmt::Write;writeln!(&mut text,$($x)*).unwrap()}};}
'''+counts+'''
    text
}
mod exact_forma{pub struct Diagnostic{pub line:u32}}
fn reference_profile(src:&str,rows:&[u32])->bool{
    let all=rows.iter().map(|&line|exact_forma::Diagnostic{line}).collect::<Vec<_>>();
'''+profile+'''
    all.iter().all(profiled)
}
fn reference_partition(paths:&[&Path])->Result<Vec<u32>,()>{
    struct E<'a>{file:Option<&'a Path>,id:u32}
    let all=paths.iter().enumerate().map(|(i,&path)|E{file:Some(path),id:i as u32}).collect::<Vec<_>>();
'''+classify+'''
    if design.is_empty() && !other.is_empty(){Err(())}else{Ok(design.iter().map(|e|e.id).collect())}
}
'''
