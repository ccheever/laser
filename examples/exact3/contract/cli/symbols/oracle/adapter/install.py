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
        text=namespace(text).replace('    collections::{BTreeMap, BTreeSet},','')
        packet=dest/'symbols/pack.rs'
        packet.write_text(packet.read_text().split('    pub fn offsets(')[0]+'}\n')
        text=text[:text.index('    fn json(')]+'}\n'+text[text.index('/// The JSON object'):]
        text=text[:text.index('fn write_symbol(')]+text[text.index('/// What [`symbols_json`]'):]
        text=text.replace('mod elements;','').replace('use elements::Element;','').replace('    elements: Vec<Element>,','').replace('    io::Write,','')
        text+='\n// '+hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()+'\n'
    else:
        text=text.replace('    fn json(', '    fn original_json(')
    graph=(here/'graph.rs').read_text()
    if live:
        text=text.replace('type Shapes = BTreeMap<(Option<u32>, String), (Option<String>, String)>;', 'type Shapes = Vec<((Option<u32>, String), (Option<String>, String))>;')
        graph=graph.replace('p.count(self.shapes.len());','''let order=self.shape_index(None);
        let rows=order.split_terminator(',').map(|s|&self.shapes[s.parse::<usize>().unwrap()]);
        p.count(rows.clone().count());''').replace('in &self.shapes {','in rows {')
        graph+='\n'+(here/'shape_index.rs').read_text()
    text+='\n'+graph+'\n'+(here/('live.rs' if live else 'capture.rs')).read_text()
    (dest/'symbols.rs').write_text(text)
    for name in ('types','hints','partial'):
        a=source/'symbols'/(name+'.rs')
        b=dest/'symbols'/a.name
        txt=a.read_text()
        if live and name=='types':
            txt=txt.replace('self.graph.shapes.contains_key(&key)','self.graph.shape_index(Some(&key))=="1"')
            txt=txt[:txt.index('/// `shapes`:')]
            txt=txt.replace('use super::{Resolver, Shapes};','use super::Resolver;')
            txt=txt.replace('use crate::sources::Sources;','').replace('use serde_json::json;','')
        if live and name=='partial':
            txt=txt.replace('collections::BTreeSet, ','').replace('graph.index.clear();','graph.scope_first=graph.definitions.len();')
            txt=txt.replace('graph.ids.clear();','').replace('graph.ambiguous.clear();','')
        if live and name=='hints': txt=message(txt).replace('scope::STATUS_CALLS, ','')
        from .hooks import patch
        txt=patch(name,txt,live)
        if live and name=='partial': txt=retry(txt)
        b.write_text(txt+"\n"+(here/(name+".rs")).read_text())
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

def namespace(text):
    # Keep the typed document and the reference sink on the existing resolver.
    # Remove both Rust lookup indexes, including their insertion and reset code.
    def change(start,end,replacement=''):
        nonlocal text
        a=text.index(start)
        text=text[:a]+replacement+text[text.index(end,a):]
    change('type Names =','/// A shape')
    change('    // Nested namespace','    /// What the syntax','    scope_first: usize,\n')
    change('        // Locals use','        self.definitions.push')
    change('        if kind == "id"','        index\n')
    change('    /// The one definition','    fn refer(')
    change('    fn id(&mut self, name:','    fn json(')
    change('        if let Some((_, to)) = self.locals','            return;', '''        if let Some(to) = local_target(&self.locals,name) {
            self.graph.refer(span,to);
''')
    return text+'\n'+(here/'lookup.rs').read_text()

def message(t):
    original='let refused = error.message.split(\'`\').nth(1).unwrap_or("").to_owned();'
    t=t.replace(original,'let refused=wording(0,&error.message,None);')
    t=t.replace('format!("the {} `{}` is declared here", a.what, a.name)','wording(3,&a.what,Some(&a.name))')
    t=t.replace('format!("the unknown action `{refused}` is supplied here")','wording(2,&refused,None)')
    marker='if let Some(at) = error.message.find('
    assert t.count(marker)==3
    a=t.index(marker)
    t=t[:a]+'error.message=wording(1,&error.message,candidate.as_deref());\n            '+t[t.index('return error;',a):]
    a=t.index(marker)
    t=t[:a]+'error.message=wording(1,&error.message,None);'+t[t.index('\n            }\n            let mut resolved',a):]
    a=t.index(marker)
    t=t[:a]+'error.message=wording(1,&error.message,Some(candidate));\n                    '+t[t.index('let mut related',a):]
    assert 'did you mean' not in t and 'wording(0' in t
    return t+'\n'+(here/'message.rs').read_text()

def retry(t):
    a=t.index('        if let Some(out) = out {')
    b=t.index('                left_out.push',a)
    t=t[:a]+'''        let again=out.as_ref().and_then(|_|contract_types::check_declarations(&file,strings.clone()).err());
        let packet=retry_packet(out.is_some(),file.routes.is_some(),&error,again.as_ref());
        let choice=super::project(packet,cli_k::cli_symbol_retry);
        if let Some(out)=out {
            if choice=="K" {
'''+t[b:]
    t=t.replace('if file.routes.is_none() {','if choice=="S" {')
    return t+'\n'+(here/'retry.rs').read_text()
