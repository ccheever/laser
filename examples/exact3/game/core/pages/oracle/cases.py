"""Retain each complete source of test inputs, generators and assertions as a
Rust test module. The adapter runs them through the original suite as well."""
from pathlib import Path
import hashlib, os, sys
root=Path(os.environ['RUST_TREE'])/'game/core/tests'
out=Path(sys.argv[1])
files=sorted(root.glob('paged*.rs'))
assert len(files)==9
(out/'cases.rs').write_text(''.join(f'#[path="{f}"] mod {f.stem};\n' for f in files))
with (out/'inputs.txt').open('w') as stream:
    for f in files+[root/'paged/registration.rs',root/'fixtures/paged-map-before.save.hex']:
        print(hashlib.sha256(f.read_bytes()).hexdigest(),f.relative_to(root),file=stream)
source=(root/'paged_set.rs').read_text()
(out/'rolls.rs').write_text(source[source.index('fn rolls'):source.index('/// The digest')])
