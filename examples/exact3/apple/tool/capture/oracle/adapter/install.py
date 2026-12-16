from pathlib import Path
import shutil, sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from workspace import original,tool

base=Path(__file__).parent
def install():
    src=tool/'src'
    orig=original/'apple/tool/src'
    (tool/'build.rs').write_text('''
fn main() {
    let work=std::env::var("CAP").unwrap();
    println!("cargo:rustc-link-search=native={work}");
    println!("cargo:rustc-link-lib=static=capture");
    println!("cargo:rustc-link-lib=static=clipboard_swift");
    println!("cargo:rerun-if-changed={work}/libclipboard_swift.a");
    println!("cargo:rerun-if-changed={work}/libcapture.a");
}
''')
    shutil.copyfile(base/'bridge.rs',src/'capture_bridge.rs')
    (src/'capture_bridge').mkdir(exist_ok=True)
    shutil.copyfile(base/'tables.rs',src/'capture_bridge/tables.rs')
    shutil.copyfile(base/'swift.rs',src/'capture_bridge/swift.rs')
    views=(base.parents[2]/'selection/oracle/adapter/views.rs').read_text()
    (src/'capture_bridge/views.rs').write_text(views[:views.index('// cp_ancestor_nodes')])
    (src/'lib.rs').write_bytes((orig/'lib.rs').read_bytes()+b'\nmod capture_bridge;\n')
    for name in ('captured_inputs.rs','sharing.rs','clipboard.rs'):
        raw=(orig/'build'/name).read_text()
        lines=raw.splitlines(keepends=True)
        body=(base/name).read_text()
        if name=='captured_inputs.rs':
            body=''.join(lines[:21]+lines[390:398]+lines[694:709])+body+'\n'+''.join(lines[446:694]+lines[1091:])
        if name=='sharing.rs':
            body+=raw[raw.index('#[derive(Default)]'):raw.index('pub(super) fn emit(')]+raw[raw.index('#[test]'):]
        assert raw.count('#[test]')==body.count('#[test]')
        (src/'build'/name).write_text(body)
    for path in ['src/build/open_url_tests.rs','tests/native_callbacks.rs','tests/clipboard.rs','tests/open_url.rs']:
        assert (tool/path).read_bytes()==(original/'apple/tool'/path).read_bytes()

if __name__=='__main__': install()
