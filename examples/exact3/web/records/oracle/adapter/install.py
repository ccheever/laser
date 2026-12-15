"""Install generated FFI as a separate crate, keeping web's forbid(unsafe_code)."""
from pathlib import Path
import shutil

def install(tree, abi):
    src = tree/'web/src'
    package = tree/'web/records-k'
    package.mkdir()
    (package/'Cargo.toml').write_text('''[package]
name = "web-records-k"
version = "0.0.0"
edition = "2021"
[lib]
path = "lib.rs"
''')
    shutil.copy(abi/'records.rs',package/'lib.rs')
    shutil.copy(abi.parent/'librecords.a',package/'librecords.a')
    (package/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-changed=librecords.a");
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=records");
}
''')
    manifest = tree/'web/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nweb-records-k = { path = "records-k" }'))
    lock = tree/'Cargo.lock'
    s = lock.read_text()
    i = s.index('dependencies = [',s.index('name = "exact-static-web"'))+len('dependencies = [')
    lock.write_text(s[:i]+'\n "web-records-k",'+s[i:]+'\n[[package]]\nname = "web-records-k"\nversion = "0.0.0"\n')
    directory=Path(__file__).parent
    diag=src/'diagnostic.rs'
    diag.write_text(diag.read_text().split('pub(crate) fn refusal')[0]+(directory/'diagnostic.rs').read_text())
    path=src/'provenance.rs'
    p=path.read_text()
    def replace(start,end,body):
        nonlocal p
        i=p.index(start)
        p=p[:i]+body+'\n'+p[p.index(end,i):]
    replace('pub(crate) fn location(', "fn source<'a>",'')
    replace('pub(crate) fn key(', '/// Each projected', '')
    replace("struct Lines<'a>",'/// Read the same plan',(directory/'ranges.rs').read_text())
    p=p.replace('((action as u64) << 32) | pc as u64','k::web_records_write_key(action as u32,pc as u32).unwrap()')
    replace('    let (start, end) = contract::edits::span_byte_range','pub(crate) fn command','''
    let mut row = [0;4];
    if !k::web_records_binding(text.as_bytes(),span.line,span.col,span.end_col,&mut row).unwrap() {return None;}
    let r = unpack(display(file,app).ok()?.into_owned(),row);
    Some((text.get(r.start..r.end)?,r))
}
''')
    path.write_text(p)
    path=src/'build_record.rs'
    p=path.read_text()
    replace('pub fn refusal(', 'fn read(','''pub fn refusal(message: impl Into<String>) -> Diagnostic {
    let msg=message.into();
    let bytes=crate::diagnostic::bytes(|dst| web_records_k::ffi::web_records_build_refusal(msg.as_bytes(),dst));
    serde_json::from_slice(&bytes).unwrap()
}''')
    path.write_text(p)
