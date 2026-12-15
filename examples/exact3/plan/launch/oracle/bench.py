"""Write the three named launch workloads and the joined K benchmark.

usage: bench.py CAPTURE_DIR OUT_DIR, where CAPTURE_DIR is the format-inputs
directory of `format_inputs.py launch`. W1 is the Notes plan, W2 the
captured plan with the most instructions (1,024 resources, 8,192
instructions, 64 KiB of text) and W3 the lead plan with 1,024 gate steps.
Build OUT_DIR/bench.lsrk with `laser build --release --static-lib
libbench.a --emit-abi benchabi`, then bench.rs against libexact_plan.rlib
with -C opt-level=3 -C panic=abort, and run `bench 2000 31`.
"""
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
plan = here.parents[1]
sys.path.insert(0, str(plan/'codec/oracle'))
sys.path.insert(0, str(plan/'format/oracle'))
from source import source
from fixtures import observations

PICK = {'W1': ('notes_derives_its_list_and_its_gated_detail', 0),
        'W2': ('a_literal_too_long_to_read_at_launch_is_not_kept', 7),
        'W3': ('lead_bounds_headers_and_first_fetch', 10)}

inputs, out = Path(sys.argv[1])/'launch_set', Path(sys.argv[2])
for w, (stem, n) in PICK.items():
    obs = [o for o in observations(inputs/(stem+'.bin')) if o[0] == 'launch' and not o[1]]
    (out/(w+'.plan')).write_bytes(obs[n][2])
(out/'bench.lsrk').write_text(source((here/'bench.lsrk').read_text()))
