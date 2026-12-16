"""Install just the origin methods in a disposable copy of Exact3."""
from pathlib import Path as P
import os, re, shutil

def methods(text,files):
    for name in files:
        new=P("oracle/adapter",name+".rs").read_text()
        entries=re.findall(r"^    (?:pub(?:\(super\))? )?fn (\w+)\b",new,re.M)
        assert entries, name
        for entry in entries:
            pattern=r"^    (?:pub(?:\(super\))? )?fn "+entry+r"\b.*?^    }"
            body=re.search(pattern,new,re.M|re.S).group()
            text,n=re.subn(pattern,lambda _:body,text,flags=re.M|re.S)
            assert n==1,entry
    return "use ce_bindings as k;\n"+text if not text.startswith("//!") else text.replace("use super::*;","use super::*;\nuse ce_bindings as k;",1)

def install_source(src):
    shared_shell="shell: ce_bindings::CeEngine" in (src/"lib.rs").read_text()
    for source,files in {"origin_hooks":["clock","hooks","access","inspection"],"terminal_reload":["reload"],"terminal_companion":["companion","terminal_input"]}.items():
        path=src/(source+".rs")
        text=methods(path.read_text(),files)
        if source=="terminal_companion": text=properties(text)
        if source=="terminal_reload": text+="\n"+P("oracle/adapter/reason.rs").read_text()
        if source=="origin_hooks": text+="\n"+P("oracle/adapter/reader.rs").read_text()
        if shared_shell and source=="origin_hooks":
            text=re.sub(r"    fn origin_shell\(.*?^    }",
                        "    fn origin_shell(&self) -> k::CeEngine { self.shell }",
                        text,flags=re.S|re.M)
        if shared_shell and source=="terminal_reload":
            text=text.replace("self.session = session.take();",
                "self.session = session.take();\n                    k::ce_shell_open(&mut self.shell,1,1).unwrap();")
            text=text.replace("session.as_mut().unwrap().take_layout_retirement(),\n                    );",
                "session.as_mut().unwrap().take_layout_retirement(),\n                    );\n                    k::ce_shell_exchange_closed(&mut self.shell,u32::from(self.closed.is_some())).unwrap();")
            assert "k::ce_shell_open" in text and "k::ce_shell_exchange_closed" in text
        path.write_text(text.replace("use exact_core_plan::{ActionHook, MAX_CLOCK};","use exact_core_plan::ActionHook;"))

def install(tree,abi):
    pkg=tree/"engine/core-engine"
    bindings=pkg/"ce-bindings"
    bindings.mkdir(exist_ok=True)
    (bindings/"Cargo.toml").write_text("""[package]
name = "ce-bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    os.environ["CE_ORIGIN_ABI"]=str(abi)
    shutil.copy(abi/"origin.rs",bindings/"lib.rs")
    (bindings/"build.rs").write_text("""
fn main() {
    println!("cargo:rerun-if-changed={}/liborigin.a", env!("CE_ORIGIN_ABI"));
    println!("cargo:rustc-link-search=native={}", env!("CE_ORIGIN_ABI"));
    println!("cargo:rustc-link-lib=static=origin");
}
""")
    manifest=pkg/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]",'[dependencies]\nce-bindings = {path="ce-bindings"}'))
    lock=tree/"Cargo.lock"
    s=lock.read_text()
    start=s.index("dependencies = [",s.index('name = "exact-core-engine"'))+len("dependencies = [")
    lock.write_text(s[:start]+'\n "ce-bindings",'+s[start:]+'\n[[package]]\nname = "ce-bindings"\nversion = "0.1.0"\n')
    install_source(pkg/"src")

def properties(text):
    start=text.index("fn negative_tab_index")
    end=text.index("impl<const DATA",start)
    return text[:start]+"""fn negative_tab_index(row:&exact_core::scene_delta::TextNode) -> bool {
    let columns=row.properties.carried();
    let v=columns.as_ref().and_then(|s|s.get(PropId::TabIndex as u16));
    let n=match v {Some(exact_core::scene_delta::columns::Value::Int(i))=>Some(*i),_=>None};
    k::ce_origin_negative(n.is_some(),n.unwrap_or_default()).unwrap()
}

"""+text[end:]
