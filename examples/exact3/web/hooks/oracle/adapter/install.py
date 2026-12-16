from pathlib import Path
import re, subprocess

here=Path(__file__).parent
def section(s,start,end):
    a=s.index(start)
    return s[a:s.index(end,a)]
def fields(s,name):
    return re.findall(r'\b(\w+): bool',section(s,'struct '+name+' {','\n}'))
def masks(s,name):
    keys=fields(s,name)
    extras=[] if name=='ColdControls' else ['self.text_node.is_some()','!self.gesture_keys.is_empty()','AUDIT']
    data=','.join(['self.'+k for k in keys]+extras)
    pack='fn mask(&self)->u64{['+data+'].into_iter().rev().fold(0,|a,b|a<<1|u64::from(b))}'
    if name=='Hooks':
        unpack=','.join(f'{k}:m&(1u64<<{i})!=0' for i,k in enumerate(keys))
        pack+='fn unpack(m:u64)->Self{Self{'+unpack+',..Self::default()}}'
    return 'impl '+name+'{'+pack+'}\n'

def instrument(body):
    def trace(m):
        return m[0]+'''
    static LOG:std::sync::OnceLock<Option<std::fs::File>>=std::sync::OnceLock::new();
    if let Some(mut file)=LOG.get_or_init(||std::env::var_os("HOOK_CALLS").map(|path|
        std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap()
    )).as_ref(){
        use std::io::Write;
        file.write_all(format!("{}\\t{}\\n",std::thread::current().name().unwrap_or("-"),"'''+m[1]+'''").as_bytes()).unwrap();
    }'''
    body,n=re.subn(r'let st = unsafe \{ laser_(web_\w+)\(.*?;',trace,body)
    assert n>0
    return body

def bindings(work):
    body=instrument((work/'abi/hooks.rs').read_text())
    (work/'observed.rs').write_text(body)
    lib=work/'libhook_ffi.rlib'
    subprocess.run(['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','hook_ffi',
        '-L','native='+str(work),'-l','static=hooks',work/'observed.rs','-o',lib],check=True)
    subprocess.run(['rustc','--edition=2021','-O',here/'literals.rs','--extern','hook_ffi='+str(lib),'-o',work/'literals'],check=True)
    return subprocess.check_output([work/'literals'],text=True)

def install(work,src,rust):
    literals=bindings(work)
    # Borrow the private range for transport, leaving sibling code intact.
    with (src/'regions.rs').open('a') as f:
        f.write('\nimpl Edit {pub(crate) fn hook_range(&mut self)->&mut std::ops::Range<usize>{&mut self.range}}\n')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text()+'\nextern crate hook_ffi;\n')
    build=src.parent/'build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
        println!("cargo:rustc-link-search={}",env!("HOOK_LIB"));
        println!("cargo:rerun-if-changed={}/libhook_ffi.rlib",env!("HOOK_LIB"));'''))
    path=src/'control/emission.rs'
    old=path.read_text()
    row=adapter_row(old)
    path.write_text(literals+row+(here/'transfer.rs').read_text()+(here/'emission.rs').read_text()+section(old,'#[cfg(test)]','pub(crate) fn parts('))
    path=src/'control.rs'
    s=path.read_text()
    # Only the sibling predicates and Reader definition are needed.
    text=(src/'control/text.rs').read_text()
    header=s[:s.index('#[path = "control/ordinary.rs"]')]
    # The old writer's private facts::door depends on its private pick().
    # Only include sibling providers reached outside that removed writer.
    facts=(src/'control/facts.rs').read_text()
    providers=section(facts,'use super::','/// `if(a||b)').replace('pick, ','')
    providers+=section(facts,'impl ColdControls {','impl Hooks {')
    providers+=section(facts,'impl Hooks {','    /// The selector')+'}\n'
    header=header.replace('#[path = "control/facts.rs"]\nmod facts;', 'mod facts {\n'+providers+'}\n')
    header+='mod text {use super::Hooks;\n'+section(text,'#[derive','    pub(super) fn text_activation')+'}}\n'
    header+=section(s,'use crate::control_emission','/// A request kernel')
    header+='pub(crate) use crate::control_emission::COLD_MODELS;\n'
    header+=section(s,'#[derive(Clone, Copy, Debug, Default','impl ColdControls {')
    header+=section(s,'#[derive(Clone, Default)]','pub(crate) fn activate')
    header+=masks(s,'Hooks')+masks(s,'ColdControls')
    flags=Path('../controls/oracle/adapter/flags.rs').read_text()
    header+='impl Hooks { '+flags[flags.index('fn control_reader'):]
    path.write_text(header+(here/'control.rs').read_text()+s[s.index('#[cfg(test)]'):])

def adapter_row(old):
    row=section(old,'pub(crate) struct RowHooks','impl RowHooks {')
    row=row.replace('contained_reach: true','contained_reach: k::web_hooks_defaults().unwrap()&1!=0')
    row=row.replace('row_input: true','row_input: k::web_hooks_defaults().unwrap()&2!=0')
    row=row.replace('press: "node._press(e)"','press: literal(7,false)').replace('click: "if(row.tag!==\'input\')"','click: literal(8,false)')
    return row
