"""Check Data's controls and pin the two new families until its next refresh."""
import hashlib
from pathlib import Path
import sys

# Run from game/data. Keep the provider's sampler and golden check.
sys.path.insert(0, str(Path('oracle').resolve()))
from golden import sample

source = Path(sys.argv[1])
rows = source.read_text().splitlines(keepends=True)
expected = Path('oracle/golden.txt').read_bytes()
legacy = '76c5d23a52e87cede77e3381bd5f5b0cebd2a12926e4a0504b3605d2bf068cba'
expanded = 'b5ecaf648116464d472b1b51ddb4089aed2ae4e67838605bfae41ef35aa50dbf'
if hashlib.sha256(''.join(sample(rows)).encode()).hexdigest() != expanded:
    sys.exit('Data controls including gdssort and gdsfields differ from pinned Rust')
if hashlib.sha256(expected).hexdigest() == legacy:
    # aa4e82d684 added vectors and left the previous control file intact.
    # Check every one of the original 2814 lines in its original order.
    base = source.with_name('before-fields-and-sort.txt')
    base.write_text(''.join(row for row in rows if row.split()[0] not in ('gdssort', 'gdsfields')))
    print(base)
else:
    print(source)
