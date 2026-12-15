source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
bash "$LANE_ROOT/laser/examples/exact3/js/admit/oracle/adapter/build.sh"
cd "$LANE_ROOT/rust"
cargo build --offline --locked -p exact-js-api
export TMPDIR="$LANE_ROOT/scratch"
python3 - <<'PY'
import os,subprocess
from pathlib import Path
tmp=Path(os.environ['TMPDIR'])
deps=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
paths=sorted({p.parent for p in deps.rglob('lib*') if p.suffix in ('.rlib','.dylib') if 'exact_js_admit' not in p.name})
common=['rustc','--edition=2021','--extern',f'exact_js_admit={tmp}/libexact_js_admit.rlib',
        '--extern',f'exact_js_api={deps}/libexact_js_api.rlib']+['-Ldependency='+str(d) for d in paths]
subprocess.run(common+['--crate-name','exact_js_prelude','--crate-type','rlib','js/prelude/src/lib.rs','-o',tmp/'libexact_js_prelude.rlib'],check=True)
for src,exe,count in [('js/admit/tests/matrix.rs','matrix',4),('js/prelude/tests/seeded.rs','seeded',2)]:
    subprocess.run(common+['--test',src,'--extern',f'exact_js_prelude={tmp}/libexact_js_prelude.rlib',
        '-C',f'link-arg={tmp}/full.o','-Ldependency='+str(tmp),'-o',tmp/exe],check=True)
    subprocess.run([tmp/exe,'--test-threads=1'],check=True)
PY
