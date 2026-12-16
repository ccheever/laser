"""Generate test-only bypasses in scratch bindings, never in the K program."""
from pathlib import Path
import re


def fault(src):
    # A default result on the Rust side skips every generated entry.
    pattern=r'^( *pub fn (?:r#)?((?:reg_|roster_|surface_match|surface_save|store_stamps|load_stamps|ce_|cl_|canvas_index|cp_surface_resource_reads)\w*|remember|restore|count|acknowledgement|append|discard|extent|read_part|set_gradients|get_gradients|describe|register|lookup|bind|issue|settle|inspect|drain)\(.*?\) -> Result<.*?, (?:LaserError|Error)> \{)$'
    def insert(match):
        name=match[2]
        return match[1]+f"""
        if let Ok(omit)=std::env::var("CE_DRAW_SKIP") {{
            if omit=="1" || omit=="{name}" {{ return Ok(Default::default()) }}
        }}
        if std::env::var_os("CE_REQUIRE_TRACE").is_some() {{eprintln!("DRAW_CALL {name}");}}"""
    text,count=re.subn(pattern,insert,src,flags=re.M)
    assert count>0
    return text
