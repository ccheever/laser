import json
import shutil
from common import root, rust, work, run, commands, libraries

libs=libraries()
shutil.copy(rust/'store/web-host/src/pool.rs',work/'original_pool.rs')
shutil.copy(root/'oracle/units.rs',work)
run('rustc',*libs,'units.rs','--extern','kbridge=libkbridge.rlib','-L.','-lstatic=wh','-o','units')
units=json.loads(run('./units'))
assert sum(units)>=1000000 and min(units)>0
shutil.copy(root/'oracle/directives.rs',work)
run('rustc','--edition=2021','directives.rs','-L.','-lstatic=directives','-o','flags')
for target in ['wasm32-unknown-unknown','aarch64-apple-darwin','wasm32-unknown-unknowx']:
    assert run('env','TARGET='+target,'./flags')==run('env','TARGET='+target,'./directives')
print(units)
(work/'more.json').write_text(json.dumps(dict(unit_counts=units,commands=commands)))
