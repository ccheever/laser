## For the lead

Use the existing WebLayoutDefaults rows field for the accumulated mask.
No change to the shared declarations is needed. The projection adapter
needs immutable plan rows, lowering facts and a caller-owned output span.
The group check builds against the sibling types file.

## Integration baseline

Two unmodified dimension tests compare entire publication hashes. Preserve
their golden files and compare failures on the same host before attribution.

Use the group order file. Plan reader sources are byte-identical with facts
and can be deduplicated. The private motion and number routines used by
the group are selected whole from vendor by oracle/dependencies.py into
support/printer.lsrk. The joined text module is base/006. The unrelated
number implementation has the basename num_text.lsrk to avoid shadowing it.

The hold at integration revision 7ed7c602af is addressed in b5d4773ae7.
Please include styles again in the lead join. The dependency selector
now qualifies every private motion, number and kernel environment
declaration. The copies under vendor are unchanged. Calling the lead
assembler on the 39 unheld groups plus styles originally reported nine
conflicts with edits. The same 40-group assembly now has none.

The native and Wasm join passed with 40 of 42 landed groups. It
includes styles and omits the independently held windows and modules.
Both artifacts export all 40 styles functions. The lead Wasm harness
passed 189 embed calls. The held list is unchanged for the lead to
update. The counts, source hashes and exact group order are in
`oracle/lead-join.json`.

Reproduce from the web root using the lead harness at 7ed7c602af with
the styles fix b5d4773ae7 and its vendored sources.

```bash
python3 -B - <<'PYTHON'
import json, os, sys, tempfile
from pathlib import Path
sys.path.insert(0, "oracle")
import join
saved = json.loads(Path("styles/oracle/lead-join.json").read_text())
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
    log = {}
    join.build(saved["groups"], Path(work), log)
    for key in ("sha256", "native64", "wasm32", "public_functions", "embed"):
        assert log[key] == saved[key], key
PYTHON
```

The css_sheet GROUPS initializer can use the generated constant table
from oracle/constants.rs. The scratch adapter scopes an alias to the
const fn edges alone. All other css_name calls use the native K export.
A joined CSS adapter can consume the same export when normalizing rows.
No additional shared record is needed.

Both inherited_dials tests compile Contract plans directly. The new
test-only plan observer passes the six compiled plans and the edited
theme through oracle/dials.lsrk separately. The original test binary
continues to call Contract directly.
