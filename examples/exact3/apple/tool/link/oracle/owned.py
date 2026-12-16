from pathlib import Path
import json,os,shutil
import sections

def run_owned(work,run,count):
    rust=Path(os.environ["RUST_TREE"])/"apple/tool"
    src=(rust/"src/build/swift_link.rs").read_text()
    code,idx=sections.project(rust)
    make=code[code.index("let ctx=SwiftLinkInputs"):code.index("let mut sources=")]
    code=code[:code.index("fn main()")].replace("crate::selection::","self::selection::")
    words=["","x"," \n"]+sum(json.loads(Path("oracle/roots.json").read_text()),[])
    code+="pub const WORDS:&[&str]=&"+json.dumps(words)+";\n"
    code+="pub fn symbols(enabled:u32,symbols:&str)->String { let mut f=[0u8;103]; let parts=[\"\";5];\n"
    fields="images select_control slider switch_control date_picker video native_views material box_shadow transform scroll_edge refresh motion native_tab_bar custom_fonts keyboard_host image_load".split()
    for i,key in enumerate(fields):
        code+=f"f[{idx[key]}]=((enabled>>{i})&1)as u8;\n"
    code+=make+" verify(&ctx,symbols).err().unwrap_or_default() }\n"
    def stmt(key):
        i=src.index(key)
        return src[i:src.index(";",i)+1]
    # Execute the exact two closures and predicates at the corresponding
    # Rust decisions. Stable index projections keep duplicate paths distinct.
    p=stmt('sources.retain(')
    q=src[src.index('.partition(|p|'):].split(';')[0]
    r=src[src.index('.filter(|path| {',src.index('.partition(|p|')):].split('.map(')[0]
    transport=src[src.index('sources.iter().any(|p| p.ends_with("TransportHost.swift"))'):]
    code+="""
pub fn source(paths:&[&std::path::Path], mode:u32)->(Vec<u32>,usize,bool){
    struct Params{compile_only:bool}
    let ctx=Params{compile_only:mode==1};
    let mut sources=paths.to_vec();
    let transport="""+transport.split("))")[0]+"""));
    if mode==3 { """+p+""" }
    let (first,other):(Vec<_>,Vec<_>)=if mode==2 {
        sources.into_iter()"""+q+"""
    } else {
        (sources.into_iter()"""+r+""".collect(),vec![])
    };
    let n=first.len();
    let mut used=vec![false;paths.len()];
    let order=first.into_iter().chain(other).map(|p|{
        let j=paths.iter().enumerate().find(|(i,v)| !used[*i] && v.as_os_str()==p.as_os_str()).unwrap().0;
        used[j]=true;
        j as u32
    }).collect();
    (order,n,transport)
}
"""
    (work/"stock.rs").write_text(code)
    shutil.copyfile("oracle/owned.rs",work/"owned.rs")
    run("rustc","--edition=2021","-O","-Awarnings","owned.rs","-L",".","-lstatic=link","-o","owned_test")
    counts=json.loads(run("./owned_test",count))
    assert counts==[count]*4
    return dict(zip(["source_rows","plist_rows","arguments","verify_symbols"],counts))
