import fcntl
import os,shutil,subprocess,re,json
from pathlib import Path as P
tmp=P(os.environ['TMPDIR'])
original=P(os.environ['RUST_TREE'])
# Serialize scratch edits even when a single stage is invoked separately.
lease=(tmp/'overlay.lock').open('a')
fcntl.flock(lease,fcntl.LOCK_EX)
root=tmp/'tree'
src=root/'engine/core-engine/src'
env=dict(os.environ,RUSTFLAGS='--cfg exact_native --cfg exact_typography',LEAN_NUM_THREADS='2',RUST_TEST_THREADS='1',CE_TRACE=str(tmp/'trace'))
def prepare():
    if not root.exists():
        shutil.copytree(original,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    # Also recover the reference inputs if a previous generated run was interrupted.
    for rel in ['engine/core-engine/build.rs','scene/src/lib.rs','engine/core/src/scene_delta_columns.rs',
                'engine/core/src/scene_delta_properties.rs']:
        if (root/rel).read_bytes()!=(original/rel).read_bytes():
            shutil.copy(original/rel,root/rel)
    for rel in ["Cargo.lock","engine/core-engine/Cargo.toml","engine/core-link/tests/fixtures/body.expr"]:
        shutil.copy(original/rel,root/rel)
    for name in ['native.rs','native_menus.rs','tab_bar.rs']:
        shutil.copy(original/'engine/core-engine/src'/name,src/name)
    shutil.copy('oracle/reference_packet.rs',src/'ce_packet.rs')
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
    path.write_text(s[:i]+s[i:].replace('pub fn publish(','#[cfg(test)] fn reference_publish(',1)+'\n#[path="ce_packet.rs"]\n'+P('oracle/harvest.rs').read_text())
    path.write_text(path.read_text().replace('pub fn publish(', '#[cfg(test)] fn reference_nav(',1)+'\n'+P('oracle/reference_navigation.rs').read_text()+P('oracle/harvest_nav.rs').read_text())
    normal=(original/'engine/core-engine/src/native.rs').read_text()
    prefix=normal[normal.index('    pub fn publish('):normal.index('    // An unresolved')]
    dialog=normal[normal.index('    pub fn publish(',normal.index('impl Dialogs')):normal.index('#[cfg(test)]\n#[path = "native_dialog_tests.rs"]')]
    with path.open('a') as f:
        f.write('\n#[cfg(not(test))] impl Navigation {\n'+prefix+'}\n#[cfg(not(test))] impl Dialogs {\n'+dialog)
    path.write_text(path.read_text()+'\n'+P('oracle/side.rs').read_text())
    env['CE_SIDE']=str(tmp/'sidetrace')
    nav=tmp/'navtrace'
    nav.write_text('')
    env['CE_NAV']=str(nav)
    tab=src/'tab_bar.rs'
    tab.write_text(tab.read_text().replace('fn publish(', '#[cfg(test)] fn reference_tabs(')+'\n'+P('oracle/adapter/tabs.rs').read_text()+P('oracle/harvest_tabs.rs').read_text())
    normal=(original/'engine/core-engine/src/tab_bar.rs').read_text()
    with tab.open('a') as f:
        f.write('\n#[cfg(not(test))]\n'+normal[normal.index('fn publish('):normal.index('/// Length-prefixed')])
    tabs=tmp/'tabtrace'
    tabs.write_text('')
    env['CE_TABS']=str(tabs)
    trace=tmp/'trace'
    trace.write_text('')
    code,text=cargo('harvest','-p','exact-core-engine','--lib','--','native::','ce_tab_inputs')
    assert not code and re.search(r'test result: ok\. [1-9]\d* passed',text)
    for path in ['native_menu_tests.rs','native_dialog_tests.rs']:
        for case in re.findall(r'#\[test\]\s+fn (\w+)',(src/path).read_text()):
            assert '::'+case+' ... ok' in text
    lines=trace.read_text().splitlines()
    lines=[l for l in lines if 'native::' in l]
    assert len({json.loads(line)[0] for line in lines})==3
    return nav.read_text(),tabs.read_text(), '\n'.join(lines)+'\n'
if __name__=='__main__':
    nav,tabs,data=harvest()
    P('oracle/nav.jsonl').write_text(nav)
    P('oracle/dialogs.jsonl').write_text(data)
    P('oracle/tabs.jsonl').write_text(tabs)
    P('oracle/side.jsonl').write_bytes((tmp/'sidetrace').read_bytes())
