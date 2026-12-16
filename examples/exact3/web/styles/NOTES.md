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

Please include styles again in the lead join. The earlier conflict
between styles and edits was resolved in b5d4773ae7 by qualifying every
private motion, number and kernel environment declaration. The copies
under vendor are unchanged. The text in base/006 matches snapshot 007.

On 3214567e the first ten groups in GROUPS.tsv, including styles and
edits, verify and build in native64 and wasm32. Both export all 40
styles functions. The lead Wasm harness passed 189 embed calls.
The file `oracle/lead-join.json` records the group order and hashes.

The larger join at 50af3e9cf5 includes all landed groups except windows,
modules and history. These 39 groups assemble without declaration
conflicts but native verification fails with LSR0203 on line 3 of
webjoined.lsrk. The import of web_assets_url_for in nodes/bytes.lsrk
selects images/vendor/contract/lower/assets/images.lsrk. That module
defines cl_images_hint and does not export web_assets_url_for. The
actual function in images/paths.lsrk is already in the joined unit.
The assembled source without styles contains the same import and
the same images.lsrk bytes. The lead can resolve the import against
the joined definitions or give the private vendor file a distinct
basename. The lead also needs to recheck the hooks and rt cutpoints
after resolving imports. No changes were made to another group.

`oracle/failures/join39.json` records the diagnostic and hashes.
To reproduce the failure use its groups with join.assemble and run
the native Lean verifier on the returned file. To reproduce the passing
ten-group build use the following from the web root at 50af3e9cf5.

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
