"""Generate K assertions only from committed answers of the pinned Rust bodies."""
import json, os
from pathlib import Path
import replay

def tests():
    sample=os.getenv('POLICY_SAMPLE')
    for i,line in enumerate(Path('oracle/review.jsonl').read_text().splitlines()):
        stem,row=json.loads(line)
        if sample and sample!=stem: continue
        emit=replay.piece if row[0]=='revision' else replay.owner
        yield f'pub fn test_lo_policy_review_{row[0]}_{i}() -> bool:\n\tfacets no_gc, fuel\n'+emit(row)
    if sample in (None,'transition'):
        yield Path('oracle/review/transition.lsrk').read_text()
