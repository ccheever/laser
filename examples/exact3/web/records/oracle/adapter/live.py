"""Rerun the same public-facing calls through the installed K adapter."""
from pathlib import Path
import json

def stage(src):
    (src/'web_records_stage_trace.rs').write_text(Path('oracle/stage_trace.rs').read_text())
    with (src/'build_record.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="web_records_stage_trace.rs"] pub(crate) mod web_records_stage_trace;\n')

def add(tree):
    src=tree/'web/src'
    stage(src)
    data=Path('oracle/harvest.rs').read_text()
    # Private receipt layouts are deliberately different. Run every
    # vector before projections through the live carriers unchanged.
    data=data[:data.index('    projections(&mut cases);')]+data[data.index('    std::fs::write(\n        std::env::var'):]
    data=data[:data.index('include!("web_records_fields.rs");')]
    (src/'web_records_live.rs').write_text(data)
    path=src/'provenance.rs'
    orig=path.read_text()
    path.write_text(orig+'\n#[cfg(test)] #[path="web_records_live.rs"] mod web_records_live;\n')
    return orig

def finish(tree,orig,vectors):
    src=tree/'web/src'
    (src/'provenance.rs').write_text(orig)
    (src/'web_records_live.rs').unlink()
    (src/'web_records_stage_trace.rs').unlink()
    (src/'build_record.rs').write_text(Path('oracle/adapter/receipt.rs').read_text())
    expected=json.loads(Path('oracle/vectors.json').read_text())
    end=next(i for i,v in enumerate(expected) if v[0]=='input_error')
    assert json.loads(vectors.read_text())==expected[:end]
    return end
