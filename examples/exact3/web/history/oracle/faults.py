"""Run committed vector tests on a dependency closure after a one-site edit."""
import json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

def closure(body, tests, entries):
    blocks={}
    imports={}
    for line in body.splitlines():
        if line.startswith('from '):
            module,names=line.split(' import ')
            imports[module]=names.split(', ')
    for match in re.finditer(r'(?m)^(?:pub )?(?:fn|record|const) (\w+)[^\n]*(?:\n\t[^\n]*)*',body):
        blocks[match[1]]=match[0]
    # Test helpers live beside the tests and are taken only when used.
    for match in re.finditer(r'(?m)^fn (web_test_\w+)[^\n]*(?:\n\t[^\n]*)*',tests):
        blocks[match[1]]=match[0]
    code='\n'.join(m[0] for m in re.finditer(r'(?m)^pub fn test_web_(\w+)_(\d+)\(\)[^\n]*(?:\n\t[^\n]*)*',tests) if m[1] in entries)
    assert code,entries
    needed=set()
    while True:
        names=set(re.findall(r'\b\w+\b',code))
        more=(names&blocks.keys())-needed
        if not more:break
        needed.update(more)
        code='\n'.join(blocks[name] for name in sorted(more))+'\n'+code
    header=[]
    for module,symbols in imports.items():
        keep=[s for s in symbols if s in names]
        if keep:header.append(module+' import '+', '.join(keep))
    return '\n'.join(header)+'\n'+code

def wasm_test(src,path):
    # The normal gate still requires all three laser test arms. This
    # separate target lets hosts without a native linker run every case.
    path.write_text(src.replace('pub fn test_web_', '@export_abi\npub fn test_web_'))
    out=path.with_suffix('.wasm')
    build=subprocess.run([os.environ['LASER'],'build',path,'--target=wasm32','--release','--lean','-o',out,'--json'],text=True,capture_output=True)
    if build.returncode: raise RuntimeError((build.stderr+build.stdout)[-900:])
    count=src.count('pub fn test_web_')
    r=json.loads(subprocess.check_output(['node','oracle/test-wasm.mjs',out,str(count)]))
    if not r['ok']: print(r,flush=True)
    return r

def try_test(src,path):
    if os.environ.get('HISTORY_TEST_WASM')=='1': return wasm_test(src,path)['ok']
    path.write_text(src)
    p=subprocess.run([os.environ['LASER'],'test',path,'--pilot-fuel','200000000','--json'],capture_output=True,text=True)
    try:r=json.loads(p.stdout)
    except ValueError: raise ValueError((p.stderr+p.stdout)[-700:])
    if r.get('ok'):
        assert r['passed']==src.count('pub fn test_web_') and r['passed']>0
        return True
    assert r.get('failed',0)>0 and r.get('fuel_exhausted')==0,r
    return False

def mutate(body,tests,work):
    faults=[
        ('instance_depths','for j in 0..<m[0]:','for j in 1..<m[0]:'),
        ('split_style','pw+%cw','pw+cw'),
        ('window_enabled','web_history_equal(a: value, b: b"_exact_auto") or ',''),
        ('window_enabled','web_history_equal(a: value, b: b"_exact_new") or ',''),
        ('window_enabled','if m[0]==1 and (m[1]==1 or link==1)','if (m[1]==1 or link==1)'),
        ('history_part','if m[4]==1 and found==0','if m[4]==0 and found==0'),
        ('settings_read','m[k+1]>=15','m[k+1]>15'),
        ('settings_read','or x==95 or x==45','or x==45'),
        ('persist_init','for i in 1..<m.len','for i in 2..<m.len'),
        ('split_site','for j in 0..<8:\n\t\tdst[j+6]','for j in 0..<7:\n\t\tdst[j+6]'),
        ('settings_read','if m[slot]!=1: continue','if (m[slot]&1)==0: continue'),
        ('split_site','if pane and modal: dst[5]=1','if modal: dst[5]=1'),
        ('route_instances','if needle.len==0: return -3','if needle.len==0: return 0'),
        ('instance_depths','if kept!=0','if kept==0'),
        ('fragment_link','if v!=0: return v\n\t\t\tlet l=web_history_save','if v==0: return v\n\t\t\tlet l=web_history_save'),
        ('fragment_link','if l!=0: return l\n\t\t\tif op!=30','if l==0: return l\n\t\t\tif op!=30'),
        ('persist_commit','persistSave();','persistSkip();'),('persist_init','m[i]==m[0]','m[i]!=m[0]'),
        ('stores_live','top!=2','top!=1'),('stores_live','id<=pc','id<pc'),('stores_live','origin=2','origin=1'),
        ('route_instances','if x==92','if x==93'),('route_instances','if ch==39','if ch==38'),
        ('tab_emit','getElementById','getElementByIx'),('tab_install','!r._exactTabs','r._exactTabs'),
        ('fragment_href','web_wrap_fragment_href(source: data','web_wrap_fragment_href(source: b""'),
        ('keep_digest','exact-web-kept-v1','exact-web-kept-v2'),('web_keep_emit','KEPT_ONE=262144','KEPT_ONE=262143'),
        ('keep_wire','if(success){row.value=answer.value;keptPersist','if(success){row.value=answer.value;lostPersist'),
        ('window_hash','b"app:"','b"apq:"'),('window_enabled','b"_exact_reuse"','b"_exact_dead"'),
        ('window_emit','routeWinAcks=new Map()','routeWinAcks=new Set()'),
        ('route_split_emit','1099511628211','1099511628210'),('route_kept_emit','keptVersion=0','keptVersion=1'),
        ('kept_wire','if m[0]==1: n=web_history_add(edit dst:, pos: n, s: b"keptFinish','if m[0]==0: n=web_history_add(edit dst:, pos: n, s: b"keptFinish'),
        ('persist_slots','m[2+m[i]]==1','m[2+m[i]]!=1'),('persist_emit','persistHydrate(i,def)','persistHydrateX(i,def)'),
        ('settings_read','b"exact:settings:"','b"other:settings:"'),
        ('fragment_link','if m[5+id*2]!=0','if m[5+id*2]==0'),
        ('keep_indices','m[at]!=1','m[at]==1'),
        ('tab_select','if (role&2)==0','if (role&2)!=0'),
        ('split_style','@container exact-split','@container exact-test'),
        ('tab_select','b"tablist"','b"badlist"'),
        ('scroll_frames','m[p+6]==40','m[p+6]==41'),
        ('scroll_client','m[9]==0 and back','m[9]==0 or back'),
        ('split_site','if width!=0','if width==0'),
        ('scroll_selector','b"[data-k^=n"','b"[data-k^=z"'),
        ('route_scroll_emit','routeScrollEpoch=0','routeScrollEpoch=1')]
    checked=set()
    for entry,old,new in faults:
        src=closure(body,tests,[entry])
        assert src.split('pub fn test_web_')[0].count(old)==1,(entry,old,src.split('pub fn test_web_')[0].count(old))
        if entry not in checked:
            assert try_test(src,work/'seeded.lsrk')
            checked.add(entry)
        if try_test(src.replace(old,new,1),work/'seeded.lsrk'):
            raise ValueError(('survived',entry,old))
        print('refused',entry,old[:45],flush=True)
        yield [entry,old,new]

BLOCK=r'(?m)^(?:pub )?(?:fn|record|const) (\w+)'

def reaching(root,group,body,tests,file):
    # Test every entry whose dependency closure holds the edited block, so
    # a helper shared across files is tested by every writer that calls it.
    mutated=(root/file).read_text()
    original=(group/file).read_text()
    if mutated==original:
        targets={m[1] for m in re.finditer(BLOCK,original)}
    else:
        at=next(i for i,(a,b) in enumerate(zip(mutated,original)) if a!=b) if mutated[:len(original)]!=original else len(original)
        targets={[m[1] for m in re.finditer(BLOCK,mutated) if m.start()<=at][-1]}
    names=sorted({m[1] for m in re.finditer(r'(?m)^pub fn test_web_(\w+)_(\d+)\(\)',tests)})
    return [n for n in names if targets & set(re.findall(r'\b\w+\b',closure(body,tests,[n])))]

if __name__=='__main__':
    root=Path.cwd()
    body='\n'.join(f.read_text() for f in sorted(root.glob('*.lsrk')))
    group=Path(__file__).resolve().parents[1]
    os.chdir(group)
    import check
    tests=check.tests()
    entries=sys.argv[1:]
    if entries[:1]==['--reach']:
        entries=reaching(root,group,body,tests,entries[1])
        # A block no test reaches is a survivor by construction.
        if not entries: sys.exit(0)
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        work=Path(temp)
        for f in list(Path('vendor').rglob('*.lsrk'))+[Path('../types.lsrk')]:
            shutil.copy(f,work/f.name)
        src=closure(body,tests,entries)
        sys.exit(0 if try_test(src,work/'probe.lsrk') else 1)
