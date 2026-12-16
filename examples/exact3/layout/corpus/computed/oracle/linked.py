"""Resolve sibling imports without adding shared code to the group's manifest."""
from pathlib import Path
from check import join, SOURCES

SHARED = ['shared.lsrk'] + ['shared/'+name+'.lsrk' for name in
    ('properties', 'nodes', 'keys', 'declarations', 'session', 'readers', 'pages')]

def imports(root=Path('.'), integrated=False):
    return join([root/p for p in SHARED if not integrated or p not in SOURCES])+'\n'
