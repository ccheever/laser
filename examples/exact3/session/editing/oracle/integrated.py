"""Measure which original edit tests reach a generated K entry point."""
from collections import defaultdict
import hashlib
import os
from pathlib import Path
import re
import shutil
from adapter.install import install
from adapter.audit import audit


def linked(tree, dest):
    session=tree/"session"
    path=session/"ses_bindings"
    path.mkdir()
    code=(dest/"editing.rs").read_text()
    # Record only a successful return from the generated binding. The
    # actual return word and all output loans continue to the real caller.
    def mark(match):
        entry=match[1]
        assert match[0].count("    Ok(out_ret)")==1,entry
        return match[0].replace("    Ok(out_ret)",f'    crate::note_edit_call("{entry}");\n    Ok(out_ret)')
    source=re.sub(r"^pub fn (ses_edit_\w+)\(.*?\) -> Result<.*?> \{[^}]*?[\s\S]*?^}",mark,code,flags=re.M)
    assert source.count("note_edit_call(")==code.count("pub fn ses_edit_")>0
    source+="""
fn note_edit_call(entry: &'static str) {
    use std::io::Write;
    static SEEN: std::sync::Mutex<Option<std::collections::BTreeSet<(String,&'static str)>>> = std::sync::Mutex::new(None);
    let thread=std::thread::current();
    if let Some(name)=thread.name() {
        let mut keys=SEEN.lock().unwrap();
        if keys.get_or_insert_with(Default::default).insert((name.to_owned(),entry)) {
            let path=std::env::var_os("SESSION_EDIT_LOG").unwrap();
            let mut out=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(out,"{}\\t{}",name,entry).unwrap();
        }
    }
}
"""
    digest=hashlib.sha256(source.encode())
    digest.update((dest/"libediting.a").read_bytes())
    name="ses_edit_"+digest.hexdigest()[:32]
    (path/"lib.rs").write_text(source)
    (path/"Cargo.toml").write_text(f'[package]\nname="{name}"\nversion="0.1.0"\nedition="2021"\n[lib]\nname="ses_bindings"\npath="lib.rs"\n')
    shutil.copyfile(dest/"libediting.a",path/("lib"+name+".a"))
    (path/"build.rs").write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
        println!("cargo:rustc-link-lib=static=ARCHIVE");
        println!("cargo:rerun-if-changed=libARCHIVE.a");
    }'''.replace("ARCHIVE",name))
    manifest=session/"Cargo.toml"
    dep='ses_bindings = {path = "ses_bindings", package = "'+name+'"}'
    manifest.write_text(manifest.read_text().replace("[dependencies]\n","[dependencies]\n"+dep+"\n",1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    at=body.index("dependencies = [",body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:at]+f'\n "{name}",'+body[at:]+f'\n[[package]]\nname = "{name}"\nversion = "0.1.0"\n')
    install(tree)


def exercise(run,tree,dest):
    cmd=("cargo","test","--release","--offline","--locked","-p","exact-session","--lib","edit::")
    log=dest/"entry.tsv"
    env={**os.environ,"SESSION_EDIT_LOG":str(log),"RUST_TEST_THREADS":"2"}
    def tests():
        output=run(*cmd,cwd=tree,env=env)
        rows=sorted(re.findall(r"^test (edit::.*?) \.\.\. ok$",output,re.M))
        assert rows and len(set(rows))==len(rows)
        return rows
    stock=tests()
    original=tree/"session/src/edit_tests.rs"
    cases=re.findall(r"^#\[test\]\s+fn (\w+)\(",original.read_text(),re.M)
    assert len(cases)==original.read_text().count("#[test]")>0
    assert sorted("edit::tests::"+name for name in cases)==[name for name in stock if name.startswith("edit::tests::")]
    linked(tree,dest)
    surface=audit(Path(os.environ['RUST_TREE'])/'session/src',tree/'session/src')
    assert tests()==stock
    hits=defaultdict(list)
    for line in log.read_text().splitlines():
        case,entry=line.split("\t")
        hits[case].append(entry)
    assert hits
    missing=sorted(set(stock)-hits.keys())
    print(len(stock),"original edit tests passed on both builds, missing calls",missing,flush=True)
    assert not missing,missing
    return dict(surface=surface,passed=len(stock),edit_tests=len(cases),hits=dict(sorted(hits.items())),without_calls=missing)
