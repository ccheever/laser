"""Only the disposable Cargo tree receives the two selection replacements."""
import shutil
from pathlib import Path

ENTRIES=('reports','navigation_chrome')

def function(src,name):
    i=src.index('pub fn '+name+'(')
    return src[i:src.index('\n}',i)+2]

def install(rust,tree,work):
    source=tree/'apple/tool/src'
    ref=rust/'apple/tool/src'
    adapter=Path('../selection/oracle/adapter')
    src=(ref/'selection.rs').read_text()
    queries=(adapter/'queries.rs').read_text()
    views=(adapter/'views.rs').read_text().split('// cp_ancestor_nodes')[0]
    (source/'at_views.rs').write_text(views)
    shutil.copyfile(work/'linkabi/selection_link.rs',source/'at_bridge.rs')
    for name in ENTRIES:
        old=function(src,name)
        new=function(queries,name)
        # A separate negative control for each forwarder. The normal path
        # never evaluates the original Rust predicate.
        original=old.split('{',1)[1].rsplit('}',1)[0]
        body=new.split('{',1)[1].rsplit('}',1)[0]
        changed=old.split('{',1)[0]+'''{
            if std::env::var("LISTS_BYPASS").as_deref()==Ok("NAME") {
                return { ORIGINAL };
            }
            let result={ FORWARD };
            if let Some(path)=std::env::var_os("LISTS_TRACE") {
                use std::io::Write;
                std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap()
                    .write_all(b"NAME\\n").unwrap();
            }
            result
        }'''.replace('NAME',name).replace('ORIGINAL',original).replace('FORWARD',body)
        src=src.replace(old,changed)
    (source/'selection.rs').write_text(src+'\n#[allow(dead_code)]\n#[path="at_views.rs"] mod at_views;\n')
    (source/'lib.rs').write_text((ref/'lib.rs').read_text()+'\n#[allow(dead_code)] mod at_bridge;\n')
    (source.parent/'build.rs').write_text('''fn main() {
        let dir=std::env::var("LISTS_ARCHIVE").unwrap();
        println!("cargo:rerun-if-env-changed=LISTS_ARCHIVE");
        println!("cargo:rerun-if-changed={dir}/libselection_link.a");
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=selection_link");
    }''')

def restore(rust,tree):
    source=tree/'apple/tool/src'
    assert source.resolve()!=(rust/'apple/tool/src').resolve()
    for name in ['selection.rs','lib.rs']:
        ref=rust/'apple/tool/src'/name
        if (source/name).read_bytes()!=ref.read_bytes():
            shutil.copyfile(ref,source/name)
    for path in [source/'at_views.rs',source/'at_bridge.rs',source.parent/'build.rs']:
        assert not (rust/path.relative_to(tree)).exists()
        path.unlink(missing_ok=True)
