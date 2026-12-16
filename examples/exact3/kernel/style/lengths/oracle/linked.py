"""Resolve sibling imports and check the flat join in the lead's source order."""
import csv
import hashlib
import json
from pathlib import Path
import re
import runpy

import groups

modules = ('relative calculation value dimension projection theme scale insets '
           'variables resolve paint grammar_ops family box_controls').split()


def verify(c):
    # Source manifests also work while a writer is updating its ledger.
    # The lead's separate aggregate check enforces all 80 ledger rows.
    with open('GROUPS.tsv') as stream:
        paths = [str(p.with_suffix('')) for row in csv.DictReader(stream, delimiter='\t')
                 for p in groups.group_paths(Path(row['group']))]
    body = c.production(paths)
    c.declared(body)
    api = runpy.run_path('shared/vendor.py')['module'](body, modules)
    sources = {'api.lsrk':api}
    for path in ('types.lsrk','records.lsrk'):
        sources[path] = (Path('shared')/path).read_text()
    imports = {}
    for path in groups.group_paths(Path('lengths')):
        names = []
        for source, symbols in re.findall(r'(?m)^from "(.*?)" import (.*)',path.read_text()):
            for name in symbols.split(', '):
                assert re.search(r'(?m)^pub (?:fn|record) '+name+r'\b',sources[source]),(path,name)
                names.append(name)
        imports[str(path)] = names
    hashes = {}
    for name, text in [('api',api),('joined',body)]:
        path = c.work/(name+'.lsrk')
        path.write_text(text)
        result = json.loads(c.run(c.laser, 'check', path, '--json'))
        assert result['ok'],result
        hashes[name] = hashlib.sha256(text.encode()).hexdigest()
    return dict(imports=imports, modules=modules, sha256=hashes)
