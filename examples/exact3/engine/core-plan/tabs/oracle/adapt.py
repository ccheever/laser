"""Mount generated bindings only in a disposable Exact3 copy."""
from pathlib import Path
from overlay import sub, here, write
import shutil

def body(code, name, text, after=''):
    start = code.index('fn '+name+'(',code.index(after))
    begin = code.index('{',start)
    end = begin + 1
    depth = 1
    while depth:
        depth += (code[end]=='{') - (code[end]=='}')
        end+=1
    return code[:begin+1]+'\n'+text+'\n'+code[end-1:]

def install(code, upstream, src):
    write(src/"tabs/windows.rs",(here/"adapter/windows.rs").read_text())
    script = (upstream.parent/'build.rs').read_text()
    script = sub(script,'fn main() {','''fn main() {
    let dir=std::env::var("CP_TABS_ABI").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=tabs");
    for file in ["libtabs.a","tabs.rs"] {
        println!("cargo:rerun-if-changed={dir}/{file}");
    }
    std::fs::copy(std::path::Path::new(&dir).join("tabs.rs"),
        std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("tabs_abi.rs")).unwrap();
''')
    write(src.parent/'build.rs',script)
    code+='\n#[allow(dead_code,unused_imports)]\nmod abi { include!(concat!(env!("OUT_DIR"),"/tabs_abi.rs")); }\n'
    code=body(code,'panel_sites','    bridge::scan(p).0')
    code=body(code,'unwrapped_panels','    bridge::scan(p).1')
    code=body(code,'facts_of',(here/'adapter/build.rs').read_text())
    code=mounted(state(code))
    # Remove both private search helpers and the original selector.
    a=code.index("    /// The navigation root a panel")
    b=code.index("/// The boot passes",a)
    return code[:a]+(here/'adapter/open.rs').read_text()+code[b:]

def state(s):
    s=body(s,'forest','''    let inner=program.downcast_ref::<Tabbed>();
    let nested=inner.and_then(|t|t.forest.downcast_ref::<Forest>());
    let bare=program.downcast_ref::<Forest>();
    match abi::cp_tabs_forest(inner.is_some(),nested.is_some(),bare.is_some()).unwrap(){
        1=>Ok(nested.unwrap()),
        2=>Ok(bare.unwrap()),
        _=>Err(Trap::Malformed{pc:0}),
    }''')
    s=body(s,'holds','''        match abi::cp_tabs_gate(self.panels,id,previous.made(path),writes.contains_key(path)).unwrap() {
            0=>Stand::Free,
            1=>{live.make(path.to_owned()); Stand::Open}
            2=>{self.sites.push(path.to_owned()); Stand::Held}
            _=>unreachable!(),
        }''')
    s=body(s,'informs_selection','        abi::cp_tabs_informs(self.nodes.len() as u32).unwrap()')
    s=body(s,'waits','        abi::cp_tabs_waits(self.waiting.len() as u32).unwrap()')
    s=body(s,'collecting_rows','''    let t=program.downcast_ref::<Tabbed>();
    abi::cp_tabs_collecting(t.is_some(),t.is_some_and(|t|t.seen.borrow().is_some())).unwrap()''')
    s=body(s,'window_link','''    let t=program.downcast_ref::<Tabbed>();
    let link=t.and_then(|t|t.window_link);
    abi::cp_tabs_window_link(t.is_some(),link.is_some()).unwrap().then(||link.unwrap())''')
    s=sub(s,'Some(tabbed) if tabbed.root => None,','Some(tabbed) if abi::cp_tabs_rows(true,tabbed.root).unwrap()==0 => None,')
    s=sub(s,'    let panels = panel_sites(p);','''    let selection=abi::cp_tab_regions_with(ROWS,WINDOWS).unwrap();
    let windows=selection>>32!=0;
    let panels = panel_sites(p);''').replace('if WINDOWS {','if windows {')
    assert s.count('asked.len() == before || asked.len() > seen.len()')==2
    s=s.replace('asked.len() == before || asked.len() > seen.len()',
        '!abi::cp_tabs_pass(before as u32,asked.len() as u32,seen.len() as u32).unwrap()')
    a=s.index('    let windowed =')
    b=s.index("        // The selection runs",a)
    s=s[:a]+'''    if abi::cp_tabs_turn(waits,moved,rendered,read,tabbed.window_link.is_some(),program.hook.is_some()).unwrap() {
'''+s[b:]
    a=s.index('    let kept: BTreeSet<_> = order')
    b=s.index('    let patch = TabPatch',a)
    return s[:a]+(here/'adapter/patch.rs').read_text()+s[b:]

def mounted(s):
    a=s.index('    let at: BTreeMap<NodesId, usize>')
    b=s.index('    Ok(Box::new(Tabbed',a)
    s=s[:a]+s[b:]
    a=s.index('        for m in (0..self.mounted.len())')
    b=s.index('        let read = match (scope.reads()',a)
    s=s[:a]+(here/'adapter/mounted.rs').read_text()+s[b:]
    a=s.index('    #[inline]\n    #[allow(clippy::too_many_arguments)]\n    fn add_mounted')
    b=s.index('impl Tree {',a)
    return s[:a]+'}\n\n'+s[b:]
