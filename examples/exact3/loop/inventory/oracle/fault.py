"""Mutation checks use only the directly affected replay rows and dependencies."""
import os
from pathlib import Path as P

def select(rows,source):
    part=os.environ.get('LO_FAULT')
    if not part: return rows,source,None
    if part in ('project','lock'):
        names=['paths','hidden','lock','project']
        raw='\n'.join(P(i+'.lsrk').read_text() for i in names)
        raw='from "base.lsrk" import base_validate, base_scalar, base_compare, base_whitespace, base_toml, base_toml_get\n'+'\n'.join(x for x in raw.splitlines() if not x.startswith('from "'))
        return [r for r in rows if r[0]=='lock'],raw,P('oracle/graph.lsrk').read_text()
    paths={'links':[],'selection':['selection'],'report':[],'directories':[],'catalog':[],'prefetch':[],'diagnostic':['diagnostic'],'snapshot':[],'inventory_walk':['entry'],'build':['build'],'paths':['path'],'lockfiles':['locks'],'hash':['digest','build','content'],'work':['work','selection'],'tree':['stat','blob','entry'],'cache':['cache']}
    tags=paths[part]
    suite=''
    if part=='selection':
        count=P('work.lsrk').read_text().split('pub fn lo_inventory_count')[1].split('\n@export_abi')[0].split('\nfn ')[0]
        return [r for r in rows if r[0] in tags],P('selection.lsrk').read_text()+'\npub fn lo_inventory_count'+count,P('oracle/selection.lsrk').read_text()
    if part in ('links','report'):
        raw=P(part+'.lsrk').read_text()+'\nfn lo_inventory_put'+P('lock.lsrk').read_text().split('fn lo_inventory_put')[1].split('\nfn ')[0]
        return [],'from "text.lsrk" import base_validate\n'+raw,P('oracle/'+part+'.lsrk').read_text()
    if part=='diagnostic':
        raw=P('hidden.lsrk').read_text()+'\n'+P('project.lsrk').read_text().split('fn lo_inventory_selected')[0]+P('diagnostic.lsrk').read_text()+'\nfn lo_inventory_put'+P('lock.lsrk').read_text().split('fn lo_inventory_put')[1].split('\nfn ')[0]
        return [r for r in rows if r[0] in tags],'from "text.lsrk" import base_scalar, base_validate, base_whitespace\n'+raw,P('oracle/diagnostic.lsrk').read_text()
    if part=='paths':
        private=P('oracle/graph.lsrk').read_text()
        suite='pub fn test_lo_inventory_utf8'+private.split('pub fn test_lo_inventory_utf8')[1].split('pub fn test_')[0]
    else:
        suite=P('oracle/'+{'lockfiles':'locks','inventory_walk':'walk'}.get(part,part)+'.lsrk').read_text()
    raw=P(part+'.lsrk').read_text()
    if part=='inventory_walk' and os.environ.get('LO_LINKS'): suite+=P('oracle/links.lsrk').read_text()
    if part=='directories':
        jobs=P('lockfiles.lsrk').read_text()
        raw='from "types.lsrk" import LoSpan\n'+P('catalog.lsrk').read_text()+jobs[jobs.index('fn lo_inventory_finish'):jobs.index('fn lo_inventory_find_lock')]+raw
    if part=='catalog': raw='from "types.lsrk" import LoSpan\n'+raw
    if part in ('snapshot','cache','lockfiles','build','inventory_walk'):
        raw=P('lockfiles.lsrk').read_text()+'\n'+P('cache.lsrk').read_text()+'\n'+P('hash.lsrk').read_text()+'\n'+P('build.lsrk').read_text()+'\n'+P('project.lsrk').read_text().splitlines()[0]+'\n'
        raw+=P('links.lsrk').read_text()+'\n'+P('tree.lsrk').read_text()+'\n'+P('inventory_walk.lsrk').read_text()+'\n'
        raw+=P('report.lsrk').read_text()+'\n'+P('snapshot.lsrk').read_text()+'\n'
    if part in ('snapshot','build','inventory_walk','lockfiles','hash','work','cache'):
        raw+= '\nfn lo_inventory_put'+P('lock.lsrk').read_text().split('fn lo_inventory_put')[1].split('\nfn ')[0]
    if part=='prefetch':
        raw+='\nfn lo_inventory_put'+P('lock.lsrk').read_text().split('fn lo_inventory_put')[1].split('\nfn ')[0]
        raw+='\nfn lo_inventory_fits'+P('hash.lsrk').read_text().split('fn lo_inventory_fits')[1].split('\nfn ')[0]
    if part=='hash': raw+='\n'+P('project.lsrk').read_text().splitlines()[0]+'\n'
    if part=='work':
        raw+='\nfn lo_inventory_fits'+P('hash.lsrk').read_text().split('fn lo_inventory_fits')[1].split('\nfn ')[0]
    raw='\n'.join(l for l in raw.splitlines() if not l.startswith('from "text.lsrk"'))
    names=[n for n in ('base_validate','base_scalar','base_compare','base_whitespace') if n in raw]
    if names: raw='from "text.lsrk" import '+', '.join(names)+'\n'+raw
    raw='\n'.join(sorted(raw.splitlines(),key=lambda x:not x.startswith('from "')))
    return [r for r in rows if r[0] in tags],raw,suite
