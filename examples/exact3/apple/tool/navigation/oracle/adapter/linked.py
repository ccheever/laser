"""Select five existing production K entries and record every call returning to Rust."""
from pathlib import Path
import re,os,subprocess,shutil,json,sys
from collections import Counter


names=('native','navigation_chrome','viewport','hrefs','appearance')

def project(directories,expected):
    # Preserve every reachable declaration, including private helpers.
    blocks={}
    for path in directories:
        text=path.read_text()
        for match in re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*',text,re.M):
            blocks[match[1]]=match[0]
    needed=set(expected)
    while True:
        missing=needed-blocks.keys()
        assert not missing,missing
        more=set(re.findall(r'\b\w+\b','\n'.join(blocks[k] for k in needed))) & blocks.keys()
        if not more-needed: break
        needed.update(more)
    return '\n\n'.join(v for k,v in blocks.items() if k in needed and k not in ('base_compare','base_validate','base_scalar','base_find'))+'\n'

def selection():
    selection=Path('../selection')
    paths=[selection/p for p in (selection/'order').read_text().splitlines() if p and not p.endswith('base/text.lsrk')]
    return project(paths,['at_selection_'+n for n in names])

def rustbody(text,name):
    start=text.index('pub fn '+name+'(')
    return text[start:text.index('\n}',start)+2]

def install(work,skip=None):
    import workspace as ws
    orig=(ws.rust/'apple/tool/src/selection.rs').read_text()
    scripts=Path('../selection/oracle/adapter')
    shims=(scripts/'queries.rs').read_text()
    for name in names:
        if name==skip: continue
        body=rustbody(shims,name)
        orig=orig.replace(rustbody(orig,name),body)
    target=ws.tool/'src'
    (target/'selection.rs').write_text(orig+'\nmod at_views;\n')
    (target/'selection/at_views.rs').write_text(ws.views())
    (target/'lib.rs').write_text((ws.rust/'apple/tool/src/lib.rs').read_text()+'\nmod at_bridge;\n')
    (target/'at_bridge.rs').write_text('include!(concat!(env!("NAV_LIB"), "/abi/linked.rs"));\n')
    shutil.copyfile('oracle/adapter/build.rs',ws.tool/'build.rs')
    ws.inventory()

def instrument(work):
    # Log after the generated wrapper checks the actual K status.
    abi=work/'abi/linked.rs'
    code=abi.read_text()
    for name in names:
        start=code.index('pub fn at_selection_'+name+'(')
        pos=code.index('    Ok(out_ret)',start)
        assert pos<code.index('\n}',start)
        code=code[:pos]+f'''
    if let Ok(log)=std::env::var("NAV_CALLS") {{
        use std::io::Write;
        std::fs::OpenOptions::new().create(true).append(true).open(log).unwrap().write_all(b"{name}\\n").unwrap();
    }}
'''+code[pos:]
    abi.write_text(code)

def suite(work,side,dependent=False,skip=None):
    import workspace as ws
    args=ws.cargo+ws.targets
    if dependent: args=ws.cargo[:-1]+['exact-macos','--no-fail-fast']
    args+=['--','--test-threads=1']
    if skip: args+=['navigation_fixture_selects_native_links_chrome_and_viewport','painted_scroll_fixture_compiles']
    label=side+('-macos' if dependent else '-tool')
    log=work/(label+'.calls')
    proc=subprocess.run(args,cwd=ws.tree,env=dict(os.environ,NAV_LIB=str(work),NAV_CALLS=str(log)),
                        text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    text=proc.stdout
    (work/(label+'.txt')).write_text(text)
    if proc.returncode:
        print(label,text[-2200:],flush=True)
        raise RuntimeError(label+' failed')
    text=re.sub(r"^(test \S+ \.\.\. )(?!(?:ok|FAILED|ignored)\b).*?^(ok|FAILED)$",r"\1\2",text,flags=re.M|re.S)
    outcomes=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)\b',text,re.M)
    counts=Counter(result for _,result in outcomes)
    totals=re.findall(r'^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',text,re.M)
    assert counts['ok'] and not counts['FAILED']
    assert [sum(int(t[i]) for t in totals) for i in [0,1]]==[counts['ok'],counts['ignored']]
    calls=Counter(log.read_text().splitlines()) if log.exists() else Counter()
    if side!='stock':
        if skip:
            assert set(names)-set(calls)=={skip}
        else:
            assert set(calls)==set(names),calls
    print(label,counts,calls,flush=True)
    return dict(counts=counts,calls=calls,command=' '.join(args),outcomes=sorted(outcomes))

def integration(work,build):
    import workspace as ws
    source=(work/'navigation.lsrk').read_text().replace('import base_find, base_validate','import base_compare, base_find, base_validate')+'\n'+selection()
    (work/'linked.lsrk').write_text(source)
    lean=build('linked.lsrk','--static-lib','liblinked.a','--emit-abi','abi')
    instrument(work)
    results={}
    try:
        for side in ['stock','linked']:
            if side=='linked': install(work)
            for dep in (False,True):
                key='exact-macos' if dep else 'exact-apple-tool'
                results.setdefault(key,{})[side]=suite(work,side,dep)
                if side=='linked':
                    a,b=results[key].values()
                    assert a.pop('outcomes')==b.pop('outcomes')
        bypass={}
        for n in names:
            install(work,n)
            result=suite(work,'bypass-'+n,skip=n)
            assert n not in result['calls']
            result.pop('outcomes')
            bypass[n]=result
        return dict(lean=lean,comparison=results,bypass=bypass,entries=len(names),refused=len(bypass))
    finally:
        ws.stock()
