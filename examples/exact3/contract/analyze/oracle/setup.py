"""Isolate the dependency closure from unrelated offline Git dependencies."""
from pathlib import Path
import os,shutil,sys,re
src=Path(os.environ['RUST_TREE']).resolve()
here=Path(__file__).resolve().parent
d=Path(os.environ['TMPDIR'])/sys.argv[1]
d.mkdir(exist_ok=True)
for p in src.iterdir():
    if p.name in ('Cargo.toml','Cargo.lock','contract','target','.git'): continue
    if not (d/p.name).exists(): (d/p.name).symlink_to(p)
(d/'contract').mkdir(exist_ok=True)
for p in (src/'contract').iterdir():
    if p.name in ('analyze','lower'):
        shutil.copytree(p,d/'contract'/p.name,dirs_exist_ok=True)
    elif not (d/'contract'/p.name).exists(): (d/'contract'/p.name).symlink_to(p)
shutil.copytree(here,d/'oracle',dirs_exist_ok=True)
for name in ["contract/analyze","contract/lower","oracle"]:
    target=d/name/'Cargo.toml'
    def absolute(m):
        p=(src/name/m[1]).resolve()
        return 'path="'+str(p)+'"' if p.name not in ('analyze','lower') else m[0]
    if name!='oracle': target.write_text(re.sub(r'path *= *"(\.\./[^"]+)"',absolute,target.read_text()))
root=(src/'Cargo.toml').read_text()
(d/'Cargo.toml').write_text('[workspace]\nexclude=["route","engine","plan","kernel","motion","num","color","host","forma","contract/syntax","contract/types"]\nmembers=["contract/analyze","contract/lower","oracle"]\n'+root[root.index('resolver ='):])
target.write_text(re.sub(r'path *= *"(\.\./[^"]+)"',absolute,target.read_text()))
lock=here/'Cargo.lock'
shutil.copy(lock if lock.exists() else src/'Cargo.lock',d/'Cargo.lock')

# Compile private reference passes only in the stock test driver. The
# reference library and its own test sources remain byte-for-byte intact.
harness=d/'oracle'/'passes.rs'
if sys.argv[1]=='stock':
    bodies=src/'contract/analyze/src'
    for module in ['gates','arity','sends']:
        shutil.copy(bodies/(module+'.rs'),d/'oracle'/('reference_'+module+'.rs'))
    rereads=(bodies/'rereads.rs').read_text()
    fn=rereads[rereads.index('fn later_read<'):rereads.index('/// Conservative slot closures')]
    harness.write_text((here/'stock_passes.rs').read_text()+fn)
else:
    harness.write_text((here/'integrated_passes.rs').read_text())

# Build the pinned CLI's own wrapper constructor in both differential
# drivers. Only the fixture producer is borrowed. Analysis runs separately.
cli = (src/'contract/cli/src/assert_scenarios.rs').read_text()
wrapper = cli[cli.index('fn build_wrapper_file('):cli.index('fn find_lifted_derive(')]
(d/'oracle/cli_wrapper.rs').write_text(wrapper)
