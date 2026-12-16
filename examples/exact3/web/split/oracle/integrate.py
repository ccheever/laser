import re, os, subprocess, json
from prepare import tree, work, regions, prepare, view_import
from pathlib import Path

adapter=Path('oracle/adapter').resolve()

def install():
    prepare()
    with (tree/'web/src/regions.rs').open('a') as f:
        f.write('\n'+(adapter/'bridge.rs').read_text())
        shared=Path(os.environ.get('WEB_PARENT','..'))/'shared/adapter/file_map.rs'
        f.write('\nmod split_map {\n'+shared.read_text()+'\n}\n')
    for file,name in [('data_library','semantic'),('data_arms','selector')]:
        with (regions/(file+'.rs')).open('a') as out:
            if file=='data_arms': out.write('\n'+view_import())
            out.write('\n'+(adapter/(name+'.rs')).read_text())
    with (regions/'data_library.rs').open('a') as out:
        out.write('\n'+(adapter/'initializers.rs').read_text()+'\n'+(adapter/'move.rs').read_text())
    a=regions/'data_arms.rs'
    a.write_text(a.read_text().replace('fn parses(', 'pub(super) fn parses('))
    parts=re.split(r'^// (\w+) (\w+)$',(adapter/'entries.rs').read_text(),flags=re.M)
    for file,name,body in zip(parts[1::3],parts[2::3],parts[3::3]):
        path=regions/(file+'.rs')
        s=path.read_text()
        m=re.search(r'\bfn '+name+r"(?:<'.>)?\(",s)
        i=s.index('{',m.end())+1
        j=s.index('\n}',i)
        path.write_text(s[:i]+body+s[j:])
    doc=regions/'data_split.rs'
    # Only the staged caller needs a fallible chain. The original reader
    # assumes an acyclic plan. K reports a malformed chain before it loops.
    s=doc.read_text()
    signature="fn chain<'p>(plan: &'p Plan, route: usize) -> Vec<&'p str>"
    assert s.count(signature)==1
    s=s.replace(signature,signature.replace("Vec<&'p str>","Result<Vec<&'p str>,String>"))
    a=s.index('    let mut routes: BTreeMap')
    b=s.index('    let mut placed',a)
    s=s[:a]+'    let mut candidates=Vec::new();\n'+(adapter/'styles.rs').read_text()+(adapter/'activations.rs').read_text()+s[b:]
    assert s.count('&files[file][range.clone()]')==1
    s=s.replace('        let activation =\n            std::str::from_utf8(&files[file][range.clone()])',
        '        let (raw,rest)=source.split_at(range.len());\n        source=rest;\n        let activation=std::str::from_utf8(raw)')
    a=s.index('        let mut module = route_module(')
    b=s.index('        let (shared, agrees)',a)
    s=s[:a]+'''        let raw=route_module(activation,census)?;
        let module=super::split_write(raw.len()+64,|dst|split_k::web_split_styles(
            &surface_store,&surface_rows,header_count,raw.as_bytes(),dst))?;
'''+s[b:]
    for start,end,source in [('        let (shared, agrees)', '    let library = match', 'group'),
                             ('    let armed: BTreeSet','    files.append(&mut region_files)', 'publish')]:
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+(adapter/(source+'.rs')).read_text()+s[b:]
    assert s.count('    files.append(&mut region_files);')==1
    doc.write_text(s.replace('    files.append(&mut region_files);',''))
    (work/'safe.rs').write_text((work/'websplit.rs').read_text())
    subprocess.run(['rustc','--edition=2021','--crate-name=split_k','--crate-type=rlib',work/'safe.rs',
                    '-O','-L',work,'-lstatic=websplit','-o',work/'libsplit_k.rlib'],check=True)

def suite(label,args):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast',*args]
    path=work/(label+'.log')
    scratch=work.parent
    with path.open('w') as fp:
        proc=subprocess.run(cmd,cwd=tree,env=dict(os.environ,RUST_TEST_THREADS='2',SPLIT_LIB=str(work),
            CARGO_NET_OFFLINE='true',TMPDIR=str(scratch),
            NODE_OPTIONS='--require='+str(adapter/'tmp.cjs'),
            RUSTC_WRAPPER=str(adapter/'wrapper.py'),RUSTDOCFLAGS=f'-L dependency={work} --extern split_k={work}/libsplit_k.rlib'),stdout=fp,stderr=subprocess.STDOUT)
    from comparison import summarize
    result=summarize(label,cmd,proc.returncode)
    print(label,result['passed'],result['failed'],flush=True)
    return result

if __name__=='__main__':
    install()
    suite('adapted',['-p','exact-static-web','--lib','data_split'])

def subjects():
    from prepare import root
    path=regions/'data_arms.rs'
    original=(root/'web/src/regions/data_arms.rs').read_text()
    i=original.index('pub(crate) fn route_test')
    j=original.index('\n}',i)+2
    body=original[i:j].replace('fn route_test','fn original_route_test',1)
    library=regions/'data_library.rs'
    previous=library.read_text()
    text=(root/'web/src/regions/data_library.rs').read_text()
    a=text.index('pub(super) fn share')
    share=text[a:text.index('\n}',a)+2].replace('fn share','fn original_share',1)
    saved=path.read_text()
    data=regions/'data_split.rs'
    stock=(root/'web/src/regions/data_split.rs').read_text()
    i=stock.index('fn boot(')
    boot=stock[i:stock.index('\n}',i)+2].replace('fn boot(', 'fn original_boot(',1)
    before=data.read_text()
    try:
        library.write_text(previous+'\n'+share+'\n'+Path('oracle/scope_order.rs').read_text())
        data.write_text(before+'\n'+boot+'\n'+Path('oracle/boot_cases.rs').read_text())
        path.write_text(saved+'\n#[cfg(test)]\n'+body+'\n'+Path('oracle/selector_cases.rs').read_text())
        res=suite('subjects',['-p','exact-static-web','--lib','web_split_generated_','--','--nocapture'])
        if res['code']==0:
            rows=json.loads(re.search(r'SPLIT-SUBJECTS (\[.*?\])',(work/'subjects.log').read_text())[1])
            assert sum(rows)==1000000 and all(rows)
            res['cases']=dict(zip(['matched','no_match','malformed'],rows))
            boots=json.loads(re.search(r'SPLIT-BOOT (\[.*?\])',(work/'subjects.log').read_text())[1])
            assert sum(boots)==1000000 and all(boots)
            res['boot_cases']=dict(zip(['success','capacity','utf8','span','shape'],boots))
        return res
    finally:
        path.write_text(saved)
        data.write_text(before)
        library.write_text(previous)

def integrated():
    install()
    results={'subjects':subjects()}
    for key,args in [
        ('adapted',['-p','exact-static-web','--lib','data_split']),
        ('scroll',['-p','exact-static-web','--test','delivery-cold-scroll']),
        ('dependent',['-p','exact-web-routes-check']),
        ('web',['-p','exact-static-web']),
        ('sdui',['-p','exact-sdui-server'])
    ]:
        results[key]=suite(key,args)
        (work/'integration.json').write_text(json.dumps(results,indent=2)+'\n')
    import trace, sites
    results['traced']=trace.trace()
    (work/'integration.json').write_text(json.dumps(results,indent=2)+'\n')
    results.update(sites.compare())
    (work/'integration.json').write_text(json.dumps(results,indent=2)+'\n')
    return results
