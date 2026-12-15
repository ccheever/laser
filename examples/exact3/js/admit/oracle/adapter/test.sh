set -euo pipefail
cd "$JA_ROOT"
bash "$JA_ROOT/oracle/adapter/build.sh"
cd "$RUST_TREE"
cargo build --offline --locked --manifest-path "$TMPDIR/project/Cargo.toml" -p exact-js-api --message-format=json >"$TMPDIR/api.jsonl"
python3 - <<'PY'
import os,subprocess,json
from pathlib import Path
tmp=Path(os.environ['TMPDIR'])
deps=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
# Keep the stock crate out of rustc's dependency search path.
paths=set()
for line in (tmp/'api.jsonl').read_text().splitlines():
    for filename in json.loads(line).get('filenames', []):
        dep=Path(filename)
        if dep.suffix in ('.rlib','.dylib','.so') and dep.parent!=deps:
            assert not list(dep.parent.glob('libexact_js_admit*'))
            paths.add(dep.parent)
common=['rustc','--edition=2021','--extern',f'exact_js_admit={tmp}/libexact_js_admit.rlib',
        '--extern',f'exact_js_api={deps}/libexact_js_api.rlib']+['-Ldependency='+str(p) for p in sorted(paths)]
subprocess.run(common+['--crate-name','exact_js_prelude','--crate-type','rlib','js/prelude/src/lib.rs','-o',tmp/'libexact_js_prelude.rlib'],check=True)
for src,exe in [('js/admit/tests/matrix.rs','matrix'),('js/prelude/tests/seeded.rs','seeded'),
                (Path(os.environ['JA_ROOT'])/'oracle/adapter/large.rs','growth')]:
    subprocess.run(common+['--test',src,'--extern',f'exact_js_prelude={tmp}/libexact_js_prelude.rlib',
        '-C',f'link-arg={tmp}/full.o','-Ldependency='+str(tmp),'-o',tmp/exe],check=True)
    subprocess.run([tmp/exe,'--test-threads=1'],check=True)
PY
