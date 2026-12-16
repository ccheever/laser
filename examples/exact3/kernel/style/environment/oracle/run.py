from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests(only=None):
    project=(here/'project.lsrk').read_text()
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    finite=[v for v in vectors if v[0]==13]
    for i in range(0,len(finite),50):
        word=''.join('\\x%02x'%c for c in b''.join(finite[i:i+50]))
        project+=f'\n@export_abi\nfn test_ks_project_{i}() -> bool:\n\tfacets fuel\n\treturn ks_project_replay(b"{word}")\n'
    # Typed writable row slices have no subview. Vary one physical array
    # at a time to exercise each undersized and oversized buffer.
    guard=project[project.index('fn ks_project_guard'):project.index('@export_abi\nfn test_ks_project_terms')]
    for name,n in [('insets',7),('fonts',7),('data',43),('arena',2)]:
        line=next(row for row in guard.splitlines() if row.startswith('\tvar '+name+':'))
        for m in (n-1,n+1):
            fn=f'ks_project_{name}_{m}'
            project+=guard.replace('ks_project_guard',fn).replace(line,line.replace(f',{n}]',f',{m}]'))
            project+=f'@export_abi\nfn test_{fn}() -> bool:\n\treturn {fn}(a: 2,b: 1,op: 0,ok: false)\n\n'
    if only=='project': return project
    callbacks=(here/'callbacks.lsrk').read_text()
    if only=='callbacks': return callbacks
    typed=(here/'typed.lsrk').read_text()
    converted=[v for v in vectors if v[0]==1]
    for i in range(0,len(converted),80):
        word=''.join('\\x%02x'%c for c in b''.join(converted[i:i+80]))
        typed+=f'\n@export_abi\nfn test_ks_typed_{i}() -> bool:\n\tfacets fuel\n\treturn ks_typed_replay(b"{word}")\n'
    if only=='typed': return typed
    resolution=[v for v in vectors if 21<=v[0]<=22]
    resolved=(here/'resolve.lsrk').read_text()
    for i in range(0,len(resolution),32):
        word=''.join('\\x%02x'%c for c in b''.join(resolution[i:i+32]))
        resolved+=f'\n@export_abi\nfn test_ks_resolve_{i}() -> bool:\n\tfacets fuel\n\treturn ks_env_resolve_replay(b"{word}")\n'
    if only=='resolve':
        return (here/'snapshot.lsrk').read_text().split('fn ks_snap_finite')[0]+resolved
    scans=[v for v in vectors if v[0]==20]
    assert len(scans)+len(resolution)==len([v for v in vectors if v[0]>=20])
    readers=(here/'readers.lsrk').read_text()
    for i in range(0,len(scans),8):
        word=''.join('\\x%02x'%c for c in b''.join(scans[i:i+8]))
        readers+=f'\n@export_abi\nfn test_ks_readers_{i}() -> bool:\n\tfacets fuel\n\treturn ks_env_rows_replay(b"{word}")\n'
    if only=='readers': return readers
    css=[v for v in vectors if v[0]==19]
    browser=(here/'browser.lsrk').read_text()
    for i in range(0,len(css),20):
        word=''.join('\\x%02x'%c for c in b''.join(css[i:i+20]))
        browser+=f'\n@export_abi\nfn test_ks_browser_{i}() -> bool:\n\tfacets fuel\n\treturn ks_env_browser_replay(b"{word}")==0\n'
    if only=='browser': return browser
    labels=[v for v in vectors if 17<=v[0]<=18]
    names=(here/'names.lsrk').read_text()
    word=''.join('\\x%02x'%c for c in b''.join(labels))
    names+=f'\n@export_abi\nfn test_ks_labels() -> bool:\n\tfacets fuel\n\treturn ks_env_label_replay(b"{word}")\n'
    if only in ('names','session'): return names
    snap=[v for v in vectors if 13<=v[0]<=16]
    vectors=[v for v in vectors if v[0]<=12]
    text=(here/'snapshot.lsrk').read_text()
    for i in range(0,len(snap),60):
        word=''.join('\\x%02x'%c for c in b''.join(snap[i:i+60]))
        text+=f'\n@export_abi\nfn test_ks_snap_{i}() -> bool:\n\tfacets fuel\n\treturn ks_snapshot_replay(b"{word}")\n'
    if only=='snapshot': return text
    text+='\n'+callbacks+'\n'+project+'\n'+typed+'\n'+resolved+'\n'+readers+'\n'+browser+'\n'+names+'\n'+(here/'replay.lsrk').read_text()
    if only=='env':
        text=(here/'replay.lsrk').read_text()
        text=text[:text.index('fn ks_ec_value')]+text[text.index('// Raw words captured'):text.index('@export_abi\nfn test_ks_cells_ties')]
        text='\n'.join(line for line in text.splitlines() if 'ks_style_cells_' not in line and 'ks_dimension_spaced' not in line)+'\n'
        vectors=[v for v in vectors if v[0] in (0,2,4,5,6,7,8,9)]
        for start,end in ((1,2),(3,4),(11,7)):
            text=text[:text.index(f'\t\telse if tag=={start}:')]+text[text.index(f'\t\telse if tag=={end}:'):]
    if only=='cells':
        text=(here/'replay.lsrk').read_text()
        vectors=[v for v in vectors if v[0] in (1,3,10,12)]
        def section(start,end):
            return text[text.index(start):text.index(end)]
        text=(text[:text.index('\t\tif tag==0:')]+
              section('\t\telse if tag==1:', '\t\telse if tag==2:').replace('else if','if',1)+
              section('\t\telse if tag==3:', '\t\telse if tag==4:')+
              section('\t\telse if tag==10:', '\t\telse if tag==7:')+
              '\treturn p==data.len\n\n'+text[text.index('@export_abi\nfn test_ks_cells_ties'):])
    for i in range(0,len(vectors),80):
        raw=b''.join(vectors[i:i+80])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_environment_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ks_replay_environment(b"{word}")\n'
    if only in ('env','cells'): return text
    import re
    return text+'\n'+re.sub('^from .* import .*$','',(root/'shared/comparison_tests.lsrk').read_text(),flags=re.M).replace('pub fn test_', 'fn test_')

def code():
    from focus import focus
    base=root/'vendor/base/snapshot/007'
    files=[base/'text.lsrk',base/'libm/integral.lsrk']+[root/('vendor/num/'+name+'.lsrk') for name in ('records','decimal','writer','lib','digits','text','utf8')]
    files.extend(root/(name+'.lsrk') for name in ('types','words','position_try','style_viewport','shared/records','shared/comparison','calc/value','calc/codec','calc/syntax','grid/names','shared/props','shared/environment','shared/linked/value','shared/linked/dimension','shared/linked/projection','shared/linked/insets','shared/linked/calculation','calc/actions','calc/projection','calc/dimension','calc/model','calc/fold','calc/index','calc/terms','calc/simplify'))
    import re
    body='\n'.join(re.sub('^from .* import .*$', '', p.read_text(), flags=re.M) for p in files)
    main='\n'.join(re.sub('^from .* import .*$', '', (here.parent/name).read_text(),flags=re.M)
                   for name in (here.parent/'SOURCES.txt').read_text().splitlines())
    return focus(body+'\n'+main,main,tests())

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    from faults import mutation_pass
    result=mutation_pass(c,sys.modules[__name__],code(),tests())
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'environment_replay.lsrk'
    if sys.argv[1:]:
        from focus import focus
        unit=(here.parent/(sys.argv[1]+'.lsrk')).read_text()
        while unit.startswith('from '): unit=unit.split('\n',1)[1]
        cases=tests(sys.argv[1])
        path.write_text(focus(code(),unit,cases)+'\n'+cases)
    else:
        path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
