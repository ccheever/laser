"""Inject independently selectable skips into the scratch ABI only."""
import json
import re
from collections import Counter


def instrument(src, binding, out):
    entries = set()
    sites = set()
    for path in sorted(src.rglob('*.rs')):
        body = path.read_text()
        ordinal = Counter()

        def label(match):
            entry = match[1]
            entries.add(entry)
            caller = re.findall(r'\bfn\s+(\w+)', body[:match.start()])[-1]
            key = f'{path.relative_to(src)}:{caller}:{entry}'
            ordinal[key] += 1
            site = f'{key}:{ordinal[key]}'
            if path.name == 'wire.rs' and entry in ('ca_wire_read', 'ca_wire_write'):
                # fixed! expands one source call into six separate impls.
                types = re.findall(r'^fixed!\((\w+),', body, re.M)
                assert types
                sites.update(f'{site}:{t}' for t in types)
                arg = f'concat!("{site}:", stringify!($t))'
            else:
                sites.add(site)
                arg = f'"{site}"'
            return match[0] + arg + ', '

        marked = re.sub(r'ca_boundary::ffi::(ca_\w+)\s*\(', label, body)
        if marked != body:
            path.write_text(marked)

    text = binding.read_text()
    for entry in sorted(entries):
        sig = re.search(r'pub fn '+entry+r'\(.*?\) -> Result<(\w+), LaserError> \{', text)
        assert sig, entry
        value = {'bool': 'false', 'u32': '0', 'u64': '0'}[sig[1]]
        signature = sig[0].replace('(', "(ca_site: &'static str, ", 1)
        text = text[:sig.start()] + signature + f'''
static SKIP: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
if let Some(skip) = SKIP.get_or_init(|| std::env::var("CA_SKIP").ok()) {{
    if skip == "{entry}" || skip == ca_site {{
        return Ok({value});
    }}
}}
''' + text[sig.end():]
    binding.write_text(text)
    (out/'entries.json').write_text(json.dumps(sorted(entries)))
    (out/'sites.json').write_text(json.dumps(sorted(sites)))
