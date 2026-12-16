from pathlib import Path
import os,shutil,subprocess,re
here=Path(__file__).resolve().parent

def render(src,rust):
    stock=rust/'contract/cli/src'
    shutil.copy(here/'packet.rs',src/'fp_packet.rs')
    orig=(stock/'forma_levels.rs').read_text()
    (src/'forma_levels.rs').write_text((orig.split("pub struct Names {")[0]+"pub struct Names;\n").replace('{self, ParamToken}','ParamToken').replace('{json, Value}','Value')+(here/'designs.rs').read_text())
    uses=(stock/'forma_uses.rs').read_text()
    start=uses.index('    let part =')
    uses=uses[:start]+'    cli_k::cli_names(text.as_bytes(),name.as_bytes()).unwrap()'+uses[uses.index('\n}',start):]
    import runpy
    replace=runpy.run_path(str(here/'replace.py'))
    uses=replace['splice'](uses,'#[derive(Default)]',"/// Every site whose style",'').replace('BindingKind, Opcode, Operand, Plan','BindingKind, Plan')
    uses=replace['splice'](uses,'    let via_token =','    // The kinds of',(here/'sites.rs').read_text())
    uses=replace['splice'](uses,'            let rd = reads','\n}',(here/'origin.rs').read_text())
    uses=uses.replace('        for b in range.iter()', (here/'parts.rs').read_text()+'        for b in range.iter()',1)
    uses=uses.replace('    let mut out = Vec::new();\n    // Each node', '    // Each node')
    (src/'forma_uses.rs').write_text(replace['spans'](replace['uses'](uses)))
    params=replace['params']((stock/'forma_params.rs').read_text())
    (src/'forma_params.rs').write_text(params+'\n'+(here/'params.rs').read_text())
    shutil.copy(here/'loans.rs',src/'fp.rs')
    (src/'lib.rs').write_text((stock/'lib.rs').read_text()+'\nmod fp;\n')
def install(work,tree,rust):
    src=tree/'contract/cli/src'
    render(src,rust)
    build(work,src,rust)

def build(work,src,rust):
    check=__import__('runpy').run_path(str(here.parent/'controls.py'))
    check['verify_sources'](src,rust)
    (work/'link.rs').write_text('#[link(name="forma",kind="static")]\nunsafe extern "C" {}\ninclude!("abi/forma.rs");\n')
    # Trace only after the generated call reports success.
    abi=(work/'abi/forma.rs').read_text()
    def traced(m):
        return m[0]+'    static ONCE: std::sync::Once = std::sync::Once::new(); ONCE.call_once(|| if let Some(path)=std::env::var_os("FP_TRACE") { use std::io::Write; let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(); f.write_all(b"'+m[1]+'\\n").unwrap(); });\n'
    abi=re.sub(r'(?ms)^pub fn (cli_\w+)\([^\n]+\{\n.*?^    LaserError::from_status\(st\)\?;\n',traced,abi)
    (work/'trace.rs').write_text(abi)
    link=work/'link.rs'
    link.write_text(link.read_text().replace('abi/forma.rs','trace.rs'))
    subprocess.run(['rustc','--edition=2024','-O','--crate-name','cli_k','--crate-type','rlib','link.rs','-L','native=.'],cwd=work,check=True)

if __name__=='__main__':
    w=Path(os.environ['CARGO_TARGET_DIR'])/'fp'
    install(w,w/'tree',Path(os.environ['RUST_TREE']))
