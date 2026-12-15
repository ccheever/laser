"""Install the public Rust shells into a scratch copy, retaining every test."""
from pathlib import Path
import os,shutil,subprocess,sys
here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE'])
d=Path.cwd()
p=here.parents[1].name
prefix='vl' if p=='validate' else 'cc'
work=d/'integration'
if not work.exists():shutil.copytree(tree,work,symlinks=True)
base=work/'contract'/p
src=base/'src'
original=tree/'contract'/p
lib=(original/'src/lib.rs').read_text()
if p=='validate':
    shell=lib[lib.index('#[derive'):lib.index('impl PlanValidationReport')]
    if (here/'dag.rs').exists():
        shell='pub mod dag;\n'+shell
        dag=(original/'src/dag.rs').read_text()
        (src/'dag.rs').write_text(dag[dag.index('use std'):dag.index('pub struct DagArena')]+(here/'dag.rs').read_text())
else:
    shell=lib[lib.index('#[derive'):lib.index('#[derive(Default)]')]
    manifest=base/'Cargo.toml'
    manifest.write_text((original/'Cargo.toml').read_text()+'\nserde_json = "1"\n')
    lock=work/'Cargo.lock'
    text=(tree/'Cargo.lock').read_text()
    i=text.index(' "serde",',text.index('name = "contract-certify"'))
    lock.write_text(text[:i]+' "serde_json",\n'+text[i:])
(src/'lib.rs').write_text(shell+(here/'lib.rs').read_text())
shutil.copy(here/'project.rs',src)
shutil.copy(d/(prefix+'.rs'),src/'bindings.rs')
(base/'build.rs').write_text(f'''fn main() {{
    println!("cargo:rustc-link-search=native={d}");
    println!("cargo:rustc-link-lib=static={prefix}");
    println!("cargo:rerun-if-changed={d}/lib{prefix}.a");
}}
''')
if sys.argv[1:]==['prepare']:sys.exit(0)
if sys.argv[1:]==['stock']:
    work=d/'stock'
    shutil.rmtree(work/'contract'/p/'examples',ignore_errors=True)
home=d/'home'
home.mkdir(exist_ok=True)
env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',HOME=str(home),CARGO_NET_OFFLINE='true',
         CARGO_HOME=os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')),
         RUSTUP_HOME=os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup')),
         RUST_TEST_THREADS='3',EXACT_SESSION_TEST_PREBUILT='1')
for cmd in [['test','--no-fail-fast','-p','contract-'+p],
            ['build','--profile','test','-p','exact-cli','--bins'],
            ['test','--no-fail-fast','-p','exact-session-verify']]:
    full=['cargo',*cmd,'--offline','--locked']
    print(' '.join(full),flush=True)
    subprocess.run(full,cwd=work,env=env,check=True)
