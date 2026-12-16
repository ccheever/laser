"""Check that every public named-lines answer depends on its actual K operation."""
import json
import re
from pathlib import Path

from seams import digest, once

# Only the seeded controls need to store a Rust owner. Expose it to Debug
# so the observer sees exactly the state of the stock receiver.
shadow = """
impl From<crate::Rust> for GridLineNames {
    fn from(value: crate::Rust) -> Self {
        let mut owner = Self::default();
        owner.1 = Some(value);
        owner
    }
}
"""
stock = {
    'valid_name': 'exact_layout_grid::is_grid_line_name(name)',
    'split_template': 'crate::Rust::split_template(s).map(|(s,r)| (s,r.into()))',
    'split_repeated_template': 'crate::Rust::split_repeated_template(s,copies).map(|(s,r)| (s,r.into()))',
    'with_explicit_tracks': 'crate::fixture().with_explicit_tracks(tracks).into()',
    'set_explicit_tracks': 'let mut r=crate::fixture(); r.set_explicit_tracks(tracks); self.1=Some(r);',
    'from_areas': 'crate::Rust::from_areas(rows).map(|a| a.map(Self::from))',
    'area_tracks': 'crate::Rust::area_tracks(rows)',
    'merge': 'let mut r=crate::fixture(); r.merge(&crate::other()); self.1=Some(r);',
    'resolve': 'crate::fixture().resolve(name)',
    'resolve_edge': 'crate::fixture().resolve_edge(name,end)',
    'resolve_nth': 'crate::fixture().resolve_nth(name,nth,tracks,unknown)',
    'resolve_span_from': 'crate::fixture().resolve_span_from(anchor,count,name,forward,tracks)',
    'resolve_pair': 'crate::fixture().resolve_pair(pair,tracks,unknown)',
}


def decoy(adapter, name):
    code = once(adapter, 'GridLineNames(RefCell<Session>);',
                'GridLineNames(RefCell<Session>, Option<crate::Rust>);')
    code = once(code, 'Self(RefCell::new(owner))', 'Self(RefCell::new(owner),None)')
    read = 'let (bytes, meta) = self.snapshot(true);'
    code = once(code, read, 'if let Some(r)=&self.1 {return r.fmt(f);}\n        ' + read)
    start = code.index('{', code.index(f'pub fn {name}(')) + 1
    end = code.index('\n' + ('' if name == 'valid_name' else '    ') + '}', start)
    # Still call the adapter. A call count alone cannot detect this fault.
    wrapper = ('\nlet reply = (|| {' + code[start:end] + '\n})();\n'
               f'if crate::ENTRY.get() != "{name}" {{ return reply; }}\n')
    return code[:start] + wrapper + stock[name] + code[end:] + shadow


def instrument(binding):
    # In the second trial only, replace a successful reply with refusal
    # or an empty count. Withhold the two writes that return just status.
    for method, substitute in [('valid', 'false'), ('areas', 'false'), ('query', 'false'),
                               ('area_tracks', '0'), ('split', '0'), ('set_tracks', 'true'),
                               ('merge', 'true')]:
        start = binding.index('{', binding.index(f'pub fn r#{method}(')) + 1
        if method not in ('set_tracks', 'merge'):
            start = binding.index('\n', binding.index('status(', start))
        binding = (binding[:start] + '\n        if crate::change() {return Ok(' +
                   substitute + ');}' + binding[start:])
    return binding


def verify(run, rust, work, abi, flags, evidence):
    adapter = Path('oracle/adapter/named_lines.rs').read_text()
    pattern = r'\bpub fn (\w+)\('
    names = re.findall(pattern, adapter)
    original = (rust / 'layout/grid/src/named_lines.rs').read_text()
    assert sorted(names) == sorted(re.findall(pattern, original)) == sorted(stock)
    main = Path('oracle/name_controls.rs').read_text()
    (work / 'names.rs').write_text(instrument((abi / 'names.rs').read_text()))
    (work / 'main.rs').write_text(main)
    refused = []
    for name in [None, *names]:
        (work / 'adapter.rs').write_text(adapter if not name else decoy(adapter, name))
        exe = work / ('verify-' + (name or 'stock'))
        run('rustc', work / 'main.rs', *flags, f'-Lnative={abi}', '-lstatic=gd', '-o', exe, cwd=rust)
        out = run(exe, reject=bool(name))
        if name:
            assert any(line.endswith('ignored K reply ' + name) for line in out.splitlines()), out[-500:]
            refused.append(name)
        else:
            assert sorted(out.splitlines()) == sorted('checked ' + n for n in names)
    evidence['controls'] = dict(adapter_sha256=digest(adapter), probe_sha256=digest(main),
                                entries=names, refused=refused)
    Path('oracle/name-controls.json').write_text(json.dumps(evidence, indent=2) + '\n')
    print('Named-lines entries',len(names),'Rust answer substitutions refused',len(refused))
