"""Turn web/tests/routes/address_refusal.rs into a crate module that
records every source its tests publish instead of building it. The
sources are the test file's own; only the build is replaced."""
import re
from pathlib import Path


def transform(text):
    text = text.replace('use exact_static_web::{build, Build};', 'use crate::{build, Build};')
    text = re.sub(r'include_str!\("([^"]+)"\)',
                  r'include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/routes/\1"))', text)
    head = 'fn publication(source: &str, mut check: impl FnMut(&exact_op::Envelope, &Path, bool)) {'
    assert text.count(head) == 1
    text = text.replace(head, head+'\n    crate::web_facts_probe::address_case(source);\n    return;')
    temp = '    let temp = tempfile::tempdir().unwrap();'
    assert text.count(temp) == 1
    text = text.replace(temp, '    let temp = std::path::PathBuf::new();').replace('temp.path()', 'temp.as_path()')
    text = text.replace('super::recorded::inline_scripts(&html)', 'html.clone()')
    names = []
    parts = text.split('#[test]\n')
    for part in parts[1:]:
        name = re.match(r'fn (\w+)\(\)', part)[1]
        body = part.split('\n}\n', 1)[0]
        # Tests that build directly assert on published files; they record nothing.
        if 'build(&Build' not in body and 'verdict_failures(' not in body:
            names.append(name)
    text = '\n'.join(parts)
    calls = ''.join(f'    {name}();\n' for name in names)
    return '#![allow(dead_code, unreachable_code, unused)]\n'+text+f'\npub(crate) fn all() {{\n{calls}}}\n', names


if __name__ == '__main__':
    import os
    text, names = transform((Path(os.environ['RUST_TREE'])/'web/tests/routes/address_refusal.rs').read_text())
    print(len(names), names)


def instrument(text):
    """Record what address_payloads computes, in the scratch copy only:
    the credential-event answer, the seed fields and seeds, and every graph
    edge request in order. The Rust behaviour is unchanged."""
    def once(old, new):
        nonlocal text
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    once('pub(super) fn has_credential_events(plan: &exact_plan::Plan) -> bool {\n',
         'pub(super) fn has_credential_events(plan: &exact_plan::Plan) -> bool {\n'
         '    let answer = has_credential_events_rust(plan);\n'
         '    crate::web_facts_probe::payload_credential(answer);\n'
         '    answer\n}\n\nfn has_credential_events_rust(plan: &exact_plan::Plan) -> bool {\n')
    once('    let mut seeds = Vec::new();\n    for site in fields {\n',
         '    crate::web_facts_probe::payload_fields(&fields);\n'
         '    let mut seeds = Vec::new();\n    for site in fields {\n')
    once('    }\n    seeds\n}\n', '    }\n    crate::web_facts_probe::payload_seeds(&seeds);\n    seeds\n}\n')
    once('    parameter: Parameter,\n) -> Result<(), String> {\n    let node = plan.node(site);\n',
         '    parameter: Parameter,\n) -> Result<(), String> {\n'
         '    crate::web_facts_probe::payload_request([0, site.0, code.offset, code.len, parameter.0 as u32, parameter.1 as u32]);\n'
         '    let node = plan.node(site);\n')
    once('        let (_, region) = plan\n            .regions_at(Some(site), node.arm)\n            .next()\n'
         '            .ok_or("a windowed scroll record needs its keyed list")?;\n',
         '        let (index, region) = plan\n            .regions_at(Some(site), node.arm)\n            .next()\n'
         '            .ok_or("a windowed scroll record needs its keyed list")?;\n'
         '        crate::web_facts_probe::payload_request([1, site.0, index as u32, 0, action as u32, parameter as u32]);\n')
    return text
