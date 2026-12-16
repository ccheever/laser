"""Invoke the lead's provider join from the tool directory, entirely in scratch."""
import json,sys
from pathlib import Path
sys.path.insert(0,str(Path('oracle').resolve()))
import combined

groups=[r['group'] for r in combined.manifest() if list(combined.sources(r['group']))]
assert {'symbols','selection','publication'} <= set(groups)
summary=combined.build(groups)
(combined.WORK/'join.json').write_text(json.dumps(summary,indent=2))
