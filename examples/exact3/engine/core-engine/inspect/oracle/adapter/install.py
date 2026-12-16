from .shell import shell
from .locations import locations
from .selection import selection, compile_app
from .publication import publication
from .runtime import runtime
from pathlib import Path as P
import os
from workspace import pkg, write

def replace(src,name,body,indent='    '):
    a=src.index('{',src.index('fn '+name+'('))+1
    b=src.index('\n'+indent+'}',a)
    return src[:a]+'\n'+body+src[b:]

def patch(src):
    src=replace(src,'fmt','''
        let mut bytes=vec![0;self.file.len()+22];
        let n=inspect_k::ce_place_fmt(self.file.as_bytes(),self.line,self.col,&mut bytes).unwrap();
        f.write_str(std::str::from_utf8(&bytes[..usize::try_from(n).unwrap()]).unwrap())''')
    return src

def install(rust,tree,abi):
    shell(rust,tree)
    dep=tree/pkg/'inspect-k'
    os.environ['INSPECT_ABI']=str(abi)
    write(dep/'Cargo.toml','[package]\nname="inspect-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    write(dep/'lib.rs',(abi/'inspect.rs').read_text())
    write(dep/'build.rs','''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("INSPECT_ABI"));
        println!("cargo:rustc-link-lib=static=inspect");
        println!("cargo:rerun-if-changed={}/libinspect.a",env!("INSPECT_ABI"));
    }''')
    write(tree/pkg/'Cargo.toml',(rust/pkg/'Cargo.toml').read_text().replace('[dependencies]','[dependencies]\ninspect-k={path="inspect-k"}',1))
    lock=locations(rust,tree,(rust/"Cargo.lock").read_text())
    at=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    write(tree/'Cargo.lock',lock[:at]+'\n "inspect-k",'+lock[at:]+'\n[[package]]\nname = "inspect-k"\nversion = "0.1.0"\n')
    path=pkg/'src/canonical.rs'
    code=(rust/path).read_text().replace('use std::collections::BTreeMap;','')
    write(tree/path,replace(code,'canonical',P('oracle/adapter/canonical.rs').read_text()))
    path=pkg/'src/development/mod.rs'
    write(tree/path,selection(publication(runtime(development(compile_app(patch((rust/path).read_text()),replace)),replace),replace)))

def development(src):
    observe=P("oracle/adapter/observe/lib.rs").read_text()
    wire=P("oracle/adapter/observe/wire.rs").read_text()
    observe=observe.replace("mod wire;", "mod wire {"+wire+"}")
    observe=observe.replace('mod k {\n    include!("bindings.rs");\n}', 'use inspect_k as k;')
    src=src.replace("use exact_plan_observe as persist;", "#[allow(dead_code)] mod persist {"+observe+"}")
    src=src.replace('type Declarations = BTreeMap<(Declaration, String), Place>;','type Declarations = String;')
    src=src.replace('declarations: BTreeMap::new()', 'declarations: String::new()')
    src=src.replace('parse_declarations(&map.declarations_json()?)','map.declarations_json()?')
    src=src[:src.index('fn parse_declarations')]+src[src.index('/// Monospace platform'):]
    src=src.replace('use serde_json::Value as Json;','use inspect_k as k;')
    src=replace(src,'declared','''
        let s=&self.inspect.dev.as_ref()?.declarations;
        let mut file=vec![0;s.len()];
        let mut loc=[0;2];
        let n=k::ce_declared(s.as_bytes(),kind as u8,name.as_bytes(),&mut file,&mut loc).unwrap();
        if n == -2 {return None}
        file.truncate(n.try_into().unwrap());
        Some(Place{file:String::from_utf8(file).unwrap(),line:loc[0],col:loc[1]})''')
    a=src.index('        let before = text.get')
    b=src.index('        let file = file',a)
    src=src[:a]+'''        let bits=k::ce_source_place(text.as_bytes(),source.start).unwrap();
        if bits==0{return None}
        let (line,col)=((bits>>32) as u32,bits as u32);
'''+src[b:]
    src=src.replace('if current == Some(revision)', 'if k::ce_check_contract_revision(current.is_some(),current.unwrap_or("").as_bytes(),revision.as_bytes()).unwrap()')
    a=src.index('    let (mut rest, mut keys')
    b=src.index('impl<const DATA',a)
    return src[:a]+'''    let mut keys=vec![0;address.len()*6+350];
    let mut ends=vec![0;address.len()];
    let mut id=[0];
    let n=k::ce_inspect_keys(address.as_bytes(),&mut keys,&mut ends,&mut id).unwrap();
    if n == -2 {return None}
    let mut at=0;
    let rows=ends[..usize::try_from(n).unwrap()].iter().map(|&end|{
        let text=std::str::from_utf8(&keys[at..end as usize]).unwrap().to_string();
        at=end as usize;
        text
    }).collect();
    Some((rows,id[0].checked_sub(1).map(|v|v as u32)))
}

'''+src[b:]
