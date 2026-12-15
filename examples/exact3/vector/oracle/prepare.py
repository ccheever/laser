import sys,pathlib
s=pathlib.Path('vector/tests/runtime_bounds.rs').read_text()
s=s[s.index('use exact_vector'):].replace('#[test]', '').replace('validate_runtime_wire,','').replace('validate_runtime_wire(', 'capture(')
pathlib.Path(sys.argv[1]).write_text(s)
import os
s=pathlib.Path('vector/tests/seed.rs').read_text()
pathlib.Path(os.environ['SEEDS']).write_text(s[s.index('/// A mutation'):])
