"""Join the declarations referenced by the input modules, once per build."""
import os,re
from pathlib import Path as P
from mutate import definitions

def linked(files,owner=False):
    base=P(os.environ.get('CE_HOME','..'))
    local='\n'.join(P(p).read_text() for p in files)+'\n'
    records=(base/'types.lsrk').read_text()+'\n'
    providers=[base/'shared'/f'{name}.lsrk' for name in ('commands','epochs','services','journal_store','shown','covered_slots')]
    providers+=[base/'state/state.lsrk',base/'publish/publisher.lsrk',base/'routes/cache.lsrk']
    symbols={}
    for path in providers:
        symbols.update(definitions(path.read_text()+'\n'))
    if owner:
        symbols.update(definitions(records))
        records=''
    imports=re.findall('^from .* import (.*)$',local,re.M)
    local=re.sub('^from .* import .*$','',local,flags=re.M)
    known=symbols.keys()|definitions(records+local).keys()
    for names in imports:
        for name in names.split(', '):
            assert name in known,name
    needed=set()
    def visit(text):
        for name in set(re.findall(r'\b\w+\b',text)) & symbols.keys()-needed:
            if name in needed: continue
            needed.add(name)
            visit(symbols[name])
    visit(local)
    body='\n'.join(v for k,v in symbols.items() if k in needed)
    body=re.sub('^pub fn ', 'fn ',body,flags=re.M).replace('@export_abi\n','')
    return records+body+'\n'+local

def build_owners(work,abi,run,laser):
    for name,kind,files in [('holds','Holds',['input_records.lsrk','holds.lsrk']),('commands','Commands',['command_store.lsrk']),('storage','Storage',['storage.lsrk'])]:
        path=work/(name+'.lsrk')
        path.write_text(linked(files,True))
        run(laser,'build',path,'--symbol-prefix','ce_input_'+name+'_','--owner','CeInput'+kind,'--release','--lean','--emit-abi',abi,'--static-lib',abi/('lib'+name+'.a'))
