"""Install the published HostSession and CrashMarkerSlot request loops."""
from pathlib import Path
import os,runpy,shutil

def restore(tree,rust):
    shutil.copy2(rust/'delivery/src/host.rs',tree/'delivery/src/host.rs')

def install(run,work,tree,rust):
    restore(tree,rust)
    root=Path('vendor/delivery/oracle/adapter')
    body=runpy.run_path(str(root/'overlay.py'))['body']
    host=runpy.run_path(str(root/'host.py'))['install_host']
    def file(name):
        assert name=='host'
        return tree/'delivery/src/host.rs'
    host(body,root,lambda n:file(n).read_text(),lambda n,text:file(n).write_text(text))
    lib=work/'delivery_k.rs'
    lib.write_text('pub mod host { include!(env!("ANDROID_BINDINGS")); }\n')
    run('rustc','--edition=2021','--crate-type=rlib',lib,'-Lnative='+str(work),'-lstatic=android_session','--out-dir',work)
    os.environ['DELIVERY_ABI']=str(work)
    os.environ['RUSTDOCFLAGS']='-Ldependency='+os.environ['MOTION_ABI']+' -Ldependency='+str(work)
