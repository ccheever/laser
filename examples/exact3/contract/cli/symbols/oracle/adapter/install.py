from pathlib import Path
import hashlib, os, shutil, subprocess

here=Path(__file__).resolve().parent
wrapper=here.parents[2]/'oracle/adapter/compiler.py'
config=sum((['--config','profile.test.package.'+p+'.opt-level=1'] for p in ('contract','contract-syntax','contract-analyze','contract-lower')),[])
suite=['cargo','test','--offline','--locked',*config,'--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
focused=['cargo','test','--offline','--locked','-p','contract','--test','it','--','symbols::','visible_fields::','--test-threads=1']

def install(work,tree,rust,live):
    source=rust/'contract/cli/src'
    dest=tree/'contract/cli/src'
    text=(source/'symbols.rs').read_text()
    text=text.replace('struct Graph {','struct Graph {\n    raw: Vec<RawElement>,')
    text=text.replace('self.element(tag, *span, attrs);','self.raw_element(tag, *span, attrs);'+('' if live else ' self.element(tag, *span, attrs);'))
    shutil.copyfile(here/'pack.rs',dest/'symbols/pack.rs')
    if live:
        subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','cli_k','-O','abi/symbols.rs','-L','native=.','-lstatic=symbols','-o','libcli_k.rlib'],cwd=work,check=True)
        os.environ.update(RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib',
                          RUSTC_WRAPPER=str(wrapper),CLI_WORK=str(work))
        text=text[:text.index('    fn json(')]+'}\n'+text[text.index('/// The JSON object'):]
        text=text[:text.index('fn write_symbol(')]+text[text.index('/// What [`symbols_json`]'):]
        text=text.replace('mod elements;','').replace('use elements::Element;','').replace('    elements: Vec<Element>,','').replace('    io::Write,','')
        text+='\n// '+hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()+'\n'
    else:
        text=text.replace('    fn json(', '    fn original_json(')
    text+='\n'+(here/'graph.rs').read_text()+'\n'+(here/('live.rs' if live else 'capture.rs')).read_text()
    (dest/'symbols.rs').write_text(text)
    for name in ('types','hints','partial'):
        a=source/'symbols'/(name+'.rs')
        b=dest/'symbols'/a.name
        txt=a.read_text()
        if live and name=='types':
            txt=txt[:txt.index('/// `shapes`:')]
        from .hooks import patch
        b.write_text(patch(name,txt,live)+"\n"+(here/(name+".rs")).read_text())
    original=(source/'lib.rs').read_text()
    if not live:
        for sig in ('pub fn compile(src:', 'pub fn compile_path_source_all('):
            at=original.index('{',original.index(sig))+1
            original=original[:at]+'\n    symbols::observe_field(src);'+original[at:]
    (dest/'lib.rs').write_text(original)

def restore(work,rust):
    dest=work/'tree/contract/cli/src'
    for name in ['symbols.rs','lib.rs','symbols/types.rs','symbols/hints.rs','symbols/partial.rs']:
        shutil.copyfile(rust/'contract/cli/src'/name,dest/name)
    (dest/'symbols/pack.rs').unlink(missing_ok=True)
