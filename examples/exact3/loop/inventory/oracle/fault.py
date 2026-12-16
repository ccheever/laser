"""Mutation checks use only the directly affected replay rows and dependencies."""
import os
from pathlib import Path as P

def select(rows,source):
    part=os.environ.get('LO_FAULT')
    if not part: return rows,source,None
    paths={'paths':['path'],'lockfiles':['locks'],'hash':['digest','build','content'],'work':['work','selection'],'tree':['stat','blob','entry'],'cache':['cache']}
    tags=paths[part]
    suite=''
    if part=='paths':
        private=P('oracle/graph.lsrk').read_text()
        suite='pub fn test_lo_inventory_utf8'+private.split('pub fn test_lo_inventory_utf8')[1].split('pub fn test_')[0]
    else:
        suite=P('oracle/'+('locks' if part=='lockfiles' else part)+'.lsrk').read_text()
    raw=P(part+'.lsrk').read_text()
    if part in ('cache','lockfiles'):
        raw=P('lockfiles.lsrk').read_text()+'\n'+P('cache.lsrk').read_text()
    if part in ('lockfiles','hash','work','cache'):
        raw+= '\nfn lo_inventory_put'+P('lock.lsrk').read_text().split('fn lo_inventory_put')[1].split('\nfn ')[0]
    if part=='hash': raw+='\n'+P('project.lsrk').read_text().splitlines()[0]+'\n'
    if part=='work':
        raw+='\nfn lo_inventory_fits'+P('hash.lsrk').read_text().split('fn lo_inventory_fits')[1].split('\nfn ')[0]
    raw='\n'.join(l for l in raw.splitlines() if not l.startswith('from "text.lsrk"'))
    names=[n for n in ('base_validate','base_scalar','base_compare','base_whitespace') if n in raw]
    if names: raw='from "text.lsrk" import '+', '.join(names)+'\n'+raw
    return [r for r in rows if r[0] in tags],raw,suite
