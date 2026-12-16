"""Check which handoffs are absent and which stock calls require a live host."""
from pathlib import Path
import check, os

tree=Path(os.environ['RUST_TREE'])
test=tree/'apple/tool/tests'
def symbols(group):
    return b'\n'.join(line for p in Path('..',group).glob('*.lsrk') for line in p.read_bytes().splitlines() if b'fn at_' in line)
def part(name,first,last=None):
    data=(test/name).read_bytes()
    i=data.index(first)
    return data[i:data.index(last,i) if last else None]
cases=[
 ('build','link_wait',symbols('link')),
 ('edits','edit_wait',part('origin/edits.rs',b'fn origin_edits_',b'fn read_record')),
 ('startup','startup_wait',part('origin_startup.rs',b'fn origin_first_window_',b'let mut device')),
 ('parked','parked_wait',part('origin_prelayout_parked.rs',b'fn drop(',b'fn seeded_parked')),
 ('fixtures','fixture_drift',(tree/'apple/swift/OriginStartup.swift').read_bytes()),
 ('seed','seed_wait',part('origin/seed.rs',b'fn with_partition')),
 ('products','stamp_wait',symbols('prebuilt'))]
body=Path('vendor/base/007/text.lsrk').read_text()
for f,fn,data in cases:
    body+='\n'+Path('repro',f+'.lsrk').read_text()
    body+=f'\npub fn test_repro_{f}() -> bool:\n\tfacets fuel\n\treturn at_products_{fn}({check.lit(data)})\n'
check.test(body,len(cases))
