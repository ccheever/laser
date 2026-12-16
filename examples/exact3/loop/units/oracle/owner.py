"""Units::owner_by_directory as the published owner map of shared/unit_owner.lsrk.

Runs after lookup.adapter, which routes Units::owner through lo_owner and
appends owner_adapter.rs. Units then keeps the table K built from the
packages instead of a HashMap, and the stock lookup goes away."""
from pathlib import Path


def adapter(dest):
    p = dest/'loop/src/units.rs'
    s = p.read_text()
    field = '    owner_by_directory: HashMap<String, String>,\n'
    assert s.count(field) == 1
    s = s.replace(field, '    owner_by_directory: LoOwnerMap,\n')
    collect = ('        let owner_by_directory =\n'
               '            packages.iter().map(|(name, p)| (p.directory.clone(), name.clone())).collect();\n')
    assert s.count(collect) == 1
    s = s.replace(collect, '        let owner_by_directory = LoOwnerMap::from_packages(&packages);\n')
    # lookup.adapter kept the stock body as stock_owner; it reads the map
    # as a HashMap, so remove it.
    start = s.index('fn stock_owner(&self, path: &str) -> Option<&str> {')
    depth, at = 0, s.index('{', start)
    while True:
        if s[at] == '{':
            depth += 1
        elif s[at] == '}':
            depth -= 1
            if depth == 0:
                break
        at += 1
    assert 'owner_by_directory.get(directory)' in s[start:at]
    s = s[:start]+s[at+1:].lstrip('\n')
    assert 'stock_owner' not in s and 'LoOwnerMap::from_packages' in s and 'struct LoOwnerMap' in s
    p.write_text(s)
