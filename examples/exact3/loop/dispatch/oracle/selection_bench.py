"""Optimized shipping Rust against the native subset adapter, with conversion."""
import os,shutil,subprocess,re
from pathlib import Path
import check as c
from adapter.full import full
from bypass import methods
work=c.work
c.work=work/'speed'
c.work.mkdir(exist_ok=True)
tree=Path(os.environ['RUST_TREE'])
source=c.overlay(tree)
full(source,work)
folder=source/'loop/src/hourly'
body=methods((folder/'subset.rs').read_text())['select'][2].replace('super::lo_port::pick','pick')
source=c.overlay(tree)
rows=(folder/'platform_tests.rs').read_text().split('fn hourly_partition_keeps_the_order_of_commands_and_grouped_rows()')[1].split('r#"')[1].split('"#')[0]
(folder/'dispatch_rows.txt').write_text(rows)
graph=work/'records'
shutil.copy(graph/'abi/dispatch.rs',folder)
for p in ['pick.rs','catalog.rs']: shutil.copy(Path('oracle/adapter')/p,folder)
with (folder/'subset.rs').open('a') as stream:
    stream.write('\n'+Path('oracle/selection_bench.rs').read_text().replace('// INSTALLED_SELECTION',body))
build=source/'loop/build.rs'
build.write_text(build.read_text().replace('fn main() {',f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={graph}");
    println!("cargo:rustc-link-lib=static=dispatch");'''))
cmd=c.cargo[:-1]+['--config','profile.test.package.exact-loop.opt-level=3','--','lo_dispatch_selection_cost','--nocapture','--test-threads=1']
env=dict(os.environ,CARGO_TARGET_DIR=str(work/'oracle-target'),CARGO_PROFILE_TEST_DEBUG='0')
log=c.work/'selection.log'
with log.open('w') as f:
    p=subprocess.run(cmd,cwd=source,env=env,stdout=f,stderr=subprocess.STDOUT)
text=log.read_text()
assert p.returncode==0 and '1 passed; 0 failed' in text,text[-1500:]
data=re.findall(r'LO_PAIR ([0-9,]+)',text)
assert len(data)==21
print(re.search(r'LO_INPUT .*',text)[0])
Path('oracle/selection-bench.csv').write_text('round,shipping_ns,k_ns,control_ns\n'+'\n'.join(data)+'\n')
