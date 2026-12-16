# Unresolved interfaces

Run from the CLI group with the lane environment loaded. Put main.lsrk
and hourly_measure.lsrk next to the proposed queue and dispatch providers
in scratch. Use `laser check` on each. Missing providers currently prevent
both checks. The row_window.lsrk compiler example needs only a sibling
copy of vendor/types.lsrk.

## Dotted TOML edits

The example below compares the local writer with the pinned editing
statements harvested by oracle/generate.py. It uses a copied declaration
at path `m#u`, with input `u.check = 'true'` and measurements 0, 0, 0,
0 and 9. The Rust result adds two keys in table u. The local editor
writes them at the root. This is a limitation of the CLI port. The test
below is expected to fail until the editor preserves dotted scopes.

```sh
export RUST_TREE="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
python3 -B - <<'PY'
import sys
sys.path.insert(0, 'oracle')
from check import *
from generate import measurements
dest = overlay('repro-doc')
src = dest/'loop/examples'
src.mkdir(exist_ok=True)
(src/'inline.rs').write_text(measurements(dest).split('fn doc(')[0]+r"""
fn main() {
    let result = stock_edit("u.check = 'true'\n", "m",
        Named { id: "m#u".into() }, [0,0,0,0,9]).unwrap();
    print!("{}", result.0);
}
""")
print(run(['cargo','run','--quiet','--offline','--locked','-p','exact-loop',
           '--example','inline'],dest,CARGO_TARGET_DIR=str(work/'focus-stock-build'),
          CARGO_PROFILE_DEV_DEBUG='0').splitlines()[-3:])
with tempfile.TemporaryDirectory(dir=work) as tmp:
    path = Path(tmp)
    (path/'dotted.lsrk').write_text(stage(path)+Path('repro/measure.lsrk').read_text())
    sys.exit(subprocess.run([laser,'test','dotted.lsrk','--json'],cwd=path).returncode)
PY
```
