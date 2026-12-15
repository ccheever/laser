"""Bind a completed mutation sweep to the toolchain and exact K and ledger bytes."""
import hashlib,json,os,sys
from pathlib import Path
p=Path('oracle/sweep-pins.json')
pins=json.loads(p.read_text()) if p.is_file() else {}
for name in sys.argv[1:]:
    source=Path(name+'.lsrk')
    ledger=Path('oracle/'+name+'-mutations.tsv')
    assert len(ledger.read_text().splitlines())>1
    pins[name]=dict(source=hashlib.sha256(source.read_bytes()).hexdigest(),
                    compiler=os.environ['K_PIN'],ledger=hashlib.sha256(ledger.read_bytes()).hexdigest())
p.write_text(json.dumps(pins,indent=2,sort_keys=True)+'\n')
