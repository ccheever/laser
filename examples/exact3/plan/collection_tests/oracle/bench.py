"""Write the three named collection workloads and the joined K benchmark.

usage: bench.py WORK OUT_DIR, where WORK holds harvest.py's records. C1
and C2 use the notes envelope collection_envelope_roundtrips_the_notes_declaration
encodes (maxima off), C3 the envelope served_extended_forms_round_trip_under_served_extended_digest
opens with decode_extended. Build OUT_DIR/bench.lsrk with `laser build
--release --static-lib libbench.a --emit-abi benchabi`, then bench.rs
against the exact_plan rlib with -C opt-level=3 -C panic=abort, and run
`bench 2000 31` pinned to one core.
"""
from pathlib import Path
import struct
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/'codec/oracle'))
sys.path.insert(0, str(here))
from source import source
import tests

work, out = Path(sys.argv[1]), Path(sys.argv[2])
found = {}
for name, op, status, _, raw in tests.gather(work):
    n = struct.unpack_from('<I', raw, 0)[0]
    reader = raw[4+n+1]
    size = struct.unpack_from('<I', raw, 4+n+3)[0]
    data = raw[4+n+7:4+n+7+size]
    if status or op != 7:
        continue
    if name.endswith('collection_envelope_roundtrips_the_notes_declaration') and reader == 1:
        found.setdefault('C1', data)
    if name.endswith('served_extended_forms_round_trip_under_served_extended_digest') and reader == 3:
        found.setdefault('C3', data)
found['C2'] = found['C1']
assert set(found) == {'C1', 'C2', 'C3'}, found.keys()
for w, b in found.items():
    (out/(w+'.bin')).write_bytes(b)
helpers = (here.parents[1]/'account/oracle/envelope.lsrk').read_text()
(out/'bench.lsrk').write_text(source(helpers+(here/'bench.lsrk').read_text()))
