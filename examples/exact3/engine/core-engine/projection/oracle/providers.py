"""Bind the same declarations as the lead's joined graph, once per build."""
from pathlib import Path as P
import os

engine=P(os.environ.get('CE_PROJECTION_ENGINE',P.cwd().parent))

def linked(paths):
    return '\n'.join(line for path in paths for line in P(path).read_text().splitlines() if not line.startswith('from "'))

def providers():
    state=(engine/'state/state.lsrk').read_text()
    start=state.index('fn ce_publication_new(')
    body=linked([engine/'types.lsrk',engine/'shared/epochs.lsrk',engine/'shared/visit_store.lsrk'])+'\n'+state[start:state.index('\n\n',start)]+'\n'

    # The lead keeps arena loans internal when flattening the graph.
    return '\n'.join(l.removeprefix('pub ') if l.startswith('pub fn ') and 'Arena[' in l else l for l in body.split('\n'))

def ledger():
    return providers()+linked(['ledger.lsrk'])

def routes():
    routing=(engine/'routes/routing.lsrk').read_text()
    return routing[:routing.index('fn ce_routes_px(')]+linked([engine/'routes/visits.lsrk'])+'\n'
