"""Run the original test generators with observation points on public calls."""
import os
import re
from pathlib import Path

root = Path(os.environ['RUST_TREE'])
src = root / 'js/value/tests/it'
out = Path(os.environ['JV_OUT'])
with (out / 'fixtures.rs').open('w') as dest:
    for name in ['json', 'decode', 'rows', 'slab']:
        s = (src / (name + '.rs')).read_text()
        tests = re.findall(r'#\[test\]\s+fn (\w+)', s)
        s = s.replace('//!', '//').replace('#[test]', '')
        if name == 'json':
            s = s.replace('json::parse(', 'crate::parse(')
            s = s.replace('json::encode(', 'crate::encode(')
            s = s.replace('let back = json::decode', 'let _ = crate::decode(&a.text(), &Shape::String); let back = json::decode')
            s = s.replace('assert_eq!(Json::Number', 'crate::number(n); assert_eq!(Json::Number')
            s = s.replace('assert_eq!(built.text()', 'crate::access(&ours, &built); assert_eq!(built.text()')
        if name == 'decode':
            s = s.replace('from_json_text(', 'crate::decode(').replace('reply_crate::decode(', 'reply_from_json_text(')
            s = s.replace('reply_from_json_slice(', 'crate::reply(')
            s = s.replace('let mut shapes =', 'crate::dag(&plan, root); let mut shapes =')
            s = s.replace('let err = Shape::from_plan', 'crate::dag(&deep_plan, combined); let err = Shape::from_plan')
        if name == 'rows':
            s = s.replace('fn window() -> Shape', 'pub(super) fn window() -> Shape')
            s = s.replace('body.join(",")', 'crate::remember(&body)')
            s = s.replace('reply_reusing(', 'crate::reuse(')
            s = s.replace('RefCell::new(Rows::default())', 'crate::fresh()')
        if name == 'slab':
            s = s.replace('include_str!("typed-slab-v1.json")', f'include_str!("{src}/typed-slab-v1.json")')
            for f in ['encode_rows','encode_rows_into','encode_rows_with_meta','encode_rows_into_with_meta','decode_rows']:
                s = s.replace(f+'(', 'crate::'+f+'(')
            s = s.replace('SlabView::open(', 'crate::open(')
            s = s.replace('SlabLayout::compile(', 'crate::compile(')
            s = s.replace('SlabLayout::with_schema(', 'crate::schema(')
            s = s.replace('SlabLayout::from_fields(', 'crate::layout(')
        print('mod', name, '{', s, 'pub fn run() {', file=dest)
        for test in tests:
            print(f'crate::case("{name}::{test}"); {test}();', file=dest)
        print('}}', file=dest)
