"""Staging for both the full generated comparisons and isolated trials."""
from pathlib import Path
import shutil

def stage(work):
    for file in ['session.rs','symbols.rs','events.rs','keybytes.rs']:
        shutil.copy(Path('oracle')/file,work)
    body=(work/'checker_body.rs').read_text()
    a=body.index('#[derive(Default)]\npub(super) struct Checker')
    fixture=(work/'events.rs').read_text().replace('    move|seed|','    c.done.0[2]=1; // connected worker\n    move|seed|')
    (work/'port_events.rs').write_text(fixture)
    adapted=body[:a]+Path('oracle/adapter/checker.rs').read_text()
    (work/'port_checker.rs').write_text(adapted.replace('#[cfg(test)]',''))
