"""Make the private edit payload observable in both scratch probes."""
from pathlib import Path
import sys
p=Path(sys.argv[1])/'migrate.rs'
s=p.read_text()
key='pub(crate) struct Edit {'
assert s.count(key)==1
p.write_text(s.replace(key,'#[derive(Debug)]\n'+key))
