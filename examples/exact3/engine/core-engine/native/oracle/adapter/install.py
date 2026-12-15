from pathlib import Path as P
import shutil

def install(root,abi):
    package=root/'engine/core-engine'
    src=package/'src'
    dep=package/'ce-native-abi'
    dep.mkdir(exist_ok=True)
    (dep/'Cargo.toml').write_text('''[package]
name="ce-native-abi"
version="0.1.0"
edition="2021"
[lib]
path="lib.rs"
''')
    shutil.copy(abi/'ce_native.rs',dep/'lib.rs')
    shutil.copy(abi/'libce_native.a',dep)
    (dep/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=ce_native");
    println!("cargo:rerun-if-changed=libce_native.a");
}
''')
    manifest=package/'Cargo.toml'
    if 'ce-native-abi' not in manifest.read_text():
        manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nce-native-abi = { path = "ce-native-abi" }'))
        lock=root/'Cargo.lock'
        text=lock.read_text()
        at=text.index('dependencies = [',text.index('name = "exact-core-engine"'))+len('dependencies = [')
        lock.write_text(text[:at]+'\n "ce-native-abi",'+text[at:]+'\n[[package]]\nname = "ce-native-abi"\nversion = "0.1.0"\n')
    path=src/'native.rs'
    text=path.read_text()
    a=text.index('    /// The dialog, part, context-menu')
    b=text.index('#[cfg(test)]\n#[path = "native_dialog_tests.rs"]',a)
    path.write_text(text[:a]+'}\n'+P('oracle/adapter/dialogs.rs').read_text()+text[b:])
    shutil.copy('oracle/adapter/menus.rs',src/'native_menus.rs')
    tab=src/'tab_bar.rs'
    head=tab.read_text().split('impl<const SELECT')[0]
    tab.write_text(head+P('oracle/adapter/tabs.rs').read_text()+P('oracle/adapter/tab_publish.rs').read_text())
    text=path.read_text()
    a=text.index('    pub fn publish(')
    b=text.index('fn drop_policy',a)
    path.write_text(text[:a]+'}\n'+P('oracle/adapter/navigation.rs').read_text()+P('oracle/adapter/nav_publish.rs').read_text()+text[b:])
    text=path.read_text()
    for name,start,end in [
        ('transfer','fn drop_policy(', 'type NativeTables = '),
        ('extract','    pub fn extract(','    pub fn node('),
        ('entry','    pub fn entry(','    pub fn visit('),
        ('field','fn command_of(', 'fn gesture_spec('),
        ('feedback','fn gesture_spec(','pub(super) fn present<'),
        ('present','pub(super) fn present<', '#[cfg(all(test, not(exact_host_appkit)))]'),
    ]:
        a=text.index(start)
        b=text.index(end,a)
        text=text[:a]+P('oracle/adapter/'+name+'.rs').read_text()+text[b:]
    path.write_text(text)
    text=path.read_text()
    a=text.index("struct RouteTree")
    b=text.index("impl Navigation {",a)
    text=text[:a]+P("oracle/adapter/retained.rs").read_text()+text[b:]
    text=text.replace("BTreeMap<u32, ","Rows<").replace("    names: BTreeMap<String, BTreeSet<u32>>,","").replace("    targets: BTreeMap<String, BTreeSet<u32>>,","")
    text=text.replace("for (&node, n) in &self.nodes {","for (&node, n) in self.nodes.iter() {")
    for name,owner in [('nav_apply','Navigation'),('dialog_apply','Dialogs')]:
        a=text.index('    pub fn apply(',text.index('impl '+owner+' {'))
        b=text.index('\n}',a)
        text=text[:a]+P('oracle/adapter/'+name+'.rs').read_text()+text[b:]
    path.write_text(text)
