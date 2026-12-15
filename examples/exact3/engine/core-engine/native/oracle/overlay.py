import os,shutil,subprocess,re,json
from pathlib import Path as P
tmp=P(os.environ['TMPDIR'])
original=P(os.environ['RUST_TREE'])
root=tmp/'tree'
src=root/'engine/core-engine/src'
env=dict(os.environ,RUSTFLAGS='--cfg exact_native --cfg exact_typography',LEAN_NUM_THREADS='2',RUST_TEST_THREADS='1',CE_TRACE=str(tmp/'trace'))
def prepare():
    if not root.exists():
        shutil.copytree(original,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    for name in ['native.rs','native_menus.rs','tab_bar.rs']:
        shutil.copy(original/'engine/core-engine/src'/name,src/name)
    shutil.copy('oracle/adapter/packet.rs',src/'ce_packet.rs')
def cargo(label,*args):
    cmd=['cargo','test','--offline','--locked',*args]
    log=tmp/(label+'.log')
    print(label,' '.join(cmd),flush=True)
    with log.open('w') as f:
        code=subprocess.call(cmd,env=env,cwd=root,stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text()
    if code: print(text[-3200:],flush=True)
    return code,text

def harvest():
    prepare()
    path=src/'native.rs'
    s=path.read_text()
    i=s.index('pub fn publish(',s.index('impl Dialogs'))
    path.write_text(s[:i]+s[i:].replace('pub fn publish(','fn reference_publish(',1)+'\n#[path="ce_packet.rs"]\n'+P('oracle/harvest.rs').read_text())
    tab=src/'tab_bar.rs'
    tab.write_text(tab.read_text().replace('fn publish(', 'fn reference_tabs(')+'\n'+P('oracle/adapter/tabs.rs').read_text()+P('oracle/harvest_tabs.rs').read_text())
    tabs=tmp/'tabtrace'
    tabs.write_text('')
    env['CE_TABS']=str(tabs)
    trace=tmp/'trace'
    trace.write_text('')
    code,text=cargo('harvest','-p','exact-core-engine','--lib','native::','ce_tab_inputs')
    assert not code and '4 passed' in text
    lines=trace.read_text().splitlines()
    lines=[l for l in lines if 'native::' in l]
    assert len({json.loads(line)[0] for line in lines})==3
    return tabs.read_text(), '\n'.join(lines)+'\n' 
if __name__=='__main__':
    tabs,data=harvest()
    P('oracle/dialogs.jsonl').write_text(data)
    P('oracle/tabs.jsonl').write_text(tabs)
