"""Inject an early return into exactly one generated Rust binding at a time."""
from pathlib import Path
import re

REPLACEMENTS={
    'cli_machine':'answer[2] ^= 1;',
    'cli_constant':'reply[0] ^= 1;',
    'cli_query_sources':'files[0] ^= 1;',
    'cli_query_overlay':'held[3] ^= 1;',
    'cli_span_label':'location[1] ^= 1;',
    'cli_component_links':'dst[0] ^= 1;',
    'cli_report':'dst[1] ^= 1;',
}

def instrument(work):
    names=[]
    def point(m):
        names.append(m[1])
        return m[0]+f'''
    if crate::SKIP.load(std::sync::atomic::Ordering::Relaxed)=={len(names)} {{
        eprintln!("early return {m[1]}");
        return Ok(Default::default());
    }}
'''
    source=(work/'abi/assertions.rs').read_text()
    edited=re.sub(r'^pub fn (cli?_\w+)\([^\n]*?\{',point,source,flags=re.M)
    for i,(name,change) in enumerate(REPLACEMENTS.items()):
        start=edited.index('pub fn '+name+'(')
        at=edited.index('    Ok(out_ret)',start)
        edited=edited[:at]+f"""
    if crate::SKIP.load(std::sync::atomic::Ordering::Relaxed)=={1001+i} && out_ret {{
        eprintln!("changed answer {name}");
        {change}
    }}
"""+edited[at:]
    assert names and len(names)==len(set(names))
    (work/'negative.rs').write_text(edited)
    return names
