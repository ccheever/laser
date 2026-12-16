"""Apply the ported bodies only inside the supplied scratch workspace."""
from pathlib import Path
import shutil,subprocess,sys

def indexed_copy(original,tree):
    # pack_test.py asks Git which wire tables belong to this checkout.
    # Both the reference and the overlay need the same source inventory.
    shutil.copytree(original,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','__pycache__'))
    subprocess.run(['git','init','-q'],cwd=tree,check=True)
    subprocess.run(['git','add','-f','.'],cwd=tree,check=True)


def prepare(original,tree,work):
    here=Path(__file__).resolve().parent
    if not tree.exists():
        indexed_copy(original,tree)
    base=tree/'toolchain'
    for path in ['toolchain/src','toolchain/tests']:
        shutil.copytree(original/path,tree/path,dirs_exist_ok=True)
    shutil.copyfile(original/'toolchain/pack.py',base/'pack.py')
    assert (original/'toolchain/tests/pack_test.py').read_bytes()==(base/'tests/pack_test.py').read_bytes()
    assert (original/'toolchain/tests/archive.rs').read_bytes()==(base/'tests/archive.rs').read_bytes()
    shutil.copyfile(here/'payload.rs',base/'src/payload.rs')
    shutil.copyfile(work/'xtc.rs',base/'src/xtc.rs')
    with (base/'src/lib.rs').open('a') as f:
        f.write('\n#[allow(dead_code, unused_imports)]\nmod xtc;\n')
    (base/'build.rs').write_text('''fn main() {
        let dir = std::env::var("XTC_LIB").unwrap();
        println!("cargo:rerun-if-env-changed=XTC_LIB");
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=xtc");
        println!("cargo:rerun-if-changed={dir}/libxtc.a");
    }
    ''')
    sys.path.insert(0,str(here.parent.parent/'storage/oracle'))
    from overlay import install,replace
    install(base)
    sys.path.insert(0,str(here.parent.parent/'transport/oracle'))
    from transport_overlay import install_transport
    install_transport(base,replace)
    sys.path.insert(0,str(here.parent.parent/'signing/oracle'))
    from signing_overlay import install_signing
    install_signing(base,replace)
    sys.path.insert(0,str(here.parent.parent/'archive/oracle'))
    from archive_overlay import install_archive
    install_archive(base,replace)
    sys.path.insert(0,str(here.parent.parent/'origin/oracle'))
    from origin_overlay import install_origin
    install_origin(base,replace)
    sys.path.insert(0,str(here.parent.parent/'client/oracle'))
    from client_overlay import install_client
    install_client(base,replace)
    sys.path.insert(0,str(here.parent.parent/'catalog/oracle'))
    from catalog_overlay import install_catalog
    install_catalog(base,replace)
    sys.path.insert(0,str(here.parent.parent/'publish/oracle'))
    from publish_overlay import install_publish
    install_publish(base,replace)
    return base
