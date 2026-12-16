"""Borrow names, tagged payloads and static slices from the K catalog."""
import ast
import json
from pathlib import Path
import re
import runpy


def declarations(root):
    tags = runpy.run_path(str(root/'tags/oracle/adapter/install.py'))
    data = tags['constant']('tables', 'TAGS_DATA')
    names = []
    shorthand = []
    while data:
        family, size = data[:2]
        length = int.from_bytes(data[2:4], 'little')
        names.append(data[4:4+size].decode())
        if family == 6:
            shorthand.extend(data[4+size:4+size+length])
        data = data[4+size+length:]
    # The tags adapter already provides the typed projections for the
    # descriptor prefix. Style ordinals share the foundation table.
    style = (root/'foundation/style_table.lsrk').read_text()
    data = ast.literal_eval(re.search(r'^const CL_STYLE_NAMES_STYLE_NAMES: Slice\[u8\]=(.+)$', style, re.M)[1])
    styles = []
    while data:
        n, provenance, tag, count = data[:4]
        styles.append((data[4+count:4+count+n].decode(), [tag,*data[4:4+count]]))
        data = data[4+count+n+provenance:]
    projected = tags['literals']().split('/// Head keys')[0]
    fixed = ','.join(f'StyleId::ALL[{wire}]' for wire in shorthand)
    payloads = ','.join(f'({json.dumps(name)}, &{wire})' for name, wire in styles)
    ids = ','.join('&['+','.join(f'StyleId::ALL[{i}]' for i in wire[1:])+']'
                   for _, wire in styles)
    return projected + f"""
const NAMES: &[&str] = &{json.dumps(names)};
const FOUNDATION_IDS: &[&[StyleId]] = &[{ids}];
const STYLE_ENTRIES: &[(&str,&[u8])] = &[{payloads}];
const SHORTHAND_IDS: &[u8] = &{shorthand};
const SHORTHAND_ROWS: &[StyleId] = &[{fixed}];
"""


def bridge(root):
    here = Path(__file__).parent
    adapter = (root/'tags/oracle/adapter/tags.rs').read_text()
    # Reuse the provider's wire conversions, without a second spelling lookup.
    tag = adapter[adapter.index('    let (fixed_styles,'):adapter.index('fn target(')]
    target = adapter[adapter.index('    let prop = ||'):adapter.index('/// Borrow an attribute target')]
    assert target.count('STYLE_LISTS[index as usize]') == 1
    target = target.replace('STYLE_LISTS[index as usize]', 'ids')
    prop = adapter[adapter.index('const fn prop_literal'):].split('\n}')[0]+'\n}'
    return (here/'descriptors.rs').read_text() + declarations(root) + prop + """
fn tag_by_id(index: u32, data: &'static [u8]) -> Option<Tag> {
""" + tag + """
fn target_by_id(index: u32, data: &'static [u8]) -> Option<AttrTarget> {
    use AttrTarget::*;
    let ids = if index >= STYLE_OFFSET {
        FOUNDATION_IDS[(index-STYLE_OFFSET) as usize]
    } else {
        STYLE_LISTS[index as usize]
    };
""" + target
