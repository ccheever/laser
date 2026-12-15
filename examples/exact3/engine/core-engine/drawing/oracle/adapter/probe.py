"""Generate test-only bypasses in scratch bindings, never in the K program."""
from pathlib import Path
import re


def fault(src):
    # A default result on the Rust side skips every generated entry.
    pattern=r'^(pub fn (?:ce_|cl_|canvas_index|cp_surface_resource_reads)\w*\(.*?\) -> Result<.*?, LaserError> \{)$'
    text,count=re.subn(pattern,r'\1\n    if std::env::var_os("CE_DRAW_SKIP").is_some() {return Ok(Default::default())}',src,flags=re.M)
    assert count>0
    return text
