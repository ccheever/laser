import os,subprocess,shutil,sys
from pathlib import Path
work=Path(os.environ['TMPDIR'])
src=Path(os.environ['RUST_TREE'])
tree=work/'tree'
here=Path(__file__).resolve().parent
if not tree.exists():
    shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
def install(name,body):
    dest=tree/'web/src'/name
    if dest.read_text()!=body:
        dest.write_text(body)
s=(src/'web/src/embed_build.rs').read_text()
install('embed_build.rs',(here/'embed.rs').read_text()+s[s.index('/// Build a self'):s.index('/// Extract the raw')])
lib=work/'libpublication.rlib'
subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','publication',
                work/'publication.rs','-L',work,'-lstatic=publication','-O','-o',lib],check=True)
os.environ.update(RUSTC_WORKSPACE_WRAPPER=str(here/'compiler.py'),PUBLICATION_LIB=str(lib),
                  CARGO_NET_OFFLINE='true',RUST_TEST_THREADS='2')
# A rebuilt archive must invalidate Cargo's scratch publisher even if the
# forwarding code stayed byte-identical.
(tree/'web/src/embed_build.rs').touch()
for package,flags in [('exact-static-web',['--lib','--test','caltrain-home']),('exact-session-web',[])]:
    cmd=['cargo','test','--locked','--offline','-p',package,*flags,'--no-fail-fast']
    print(' '.join(cmd),flush=True)
    status=subprocess.run(cmd,cwd=tree)
    if status.returncode: sys.exit(status.returncode)
