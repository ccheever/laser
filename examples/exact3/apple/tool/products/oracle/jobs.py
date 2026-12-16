from pathlib import Path
import re

def section(text,a,b):
    start=text.index(a)
    return text[start:text.index(b,start)]

def harvest(tree,work,run):
    rust=(tree/'apple/tool/src/build.rs').read_text()
    source=Path('oracle/jobs.rs').read_text()
    first=section(rust,'let appearance_acceptance','let engine =')
    second=section(rust,'let navigation_acceptance','let mut has_acceptance')
    other=['tabs_acceptance','fields_acceptance','image_acceptance','vector_acceptance','alerts_acceptance']
    extra=[re.search(r'\b'+k+r': (.*),',rust)[1] for k in other]
    origin=tree/'apple/tool/tests/origin'
    probes=re.findall(r'"([a-z-]+)"',(origin/'fixtures.rs').read_text().split('];')[0])
    probes+=re.findall(r'"([a-z-]+)"',(origin/'edits.rs').read_text().split('pub(super) const SEEDS')[1].split('];')[0])
    source=source.replace('/* PROBES */',','.join('"'+s+'"' for s in probes+['background-edit']))
    regions={
        'LABEL': section(rust,'let platform =','let mut standalone_drawers'),
        'NAME': section(rust,'let engine =','let matrix ='),
        'ID': section(rust,'let identifier = format!','let executable ='),
        'ACTION': section(rust,'enum BuildAction','pub(crate) fn build_preparing'),
        'INITIAL': section(rust,'let compile_only','let mut own')+section(rust,'let probe =','let app_dir ='),
        'TARGET': section(rust,'let target = match action','let (compiled, selected)'),
        'FIXTURES': first+second,
        'OTHER': ',\n'.join(extra),
        'PREBUILD':section(rust,'pub fn prebuild(','pub(crate) use catalogue')+section(rust,'pub fn prebuild_resident','include!'),
        'OUTPUT':section(rust,'let matrix =','fs::create_dir_all(&out)'),
        'SDK':section(rust,'let sdk_name =','let (triple, minimum_os)'),
        'ARCHIVE':section(rust,'let archive_root','let appearance_acceptance'),
    }
    for marker,body in regions.items():
        source=source.replace('// '+marker,body)
    (work/'jobs.rs').write_text(source)
    run(['rustc','--edition=2021','--cfg','test','jobs.rs'])
    apps=set(re.findall(r'"([-a-z]+)"',first+second+' '.join(extra)))
    apps.update(['','hello','notebook','navigation-late-scroll-one','phase-urls-1','native-callbacks-a','apple-vectors-grid','λ'])
    apps.update(name+'x' for name in list(apps))
    return run(['./jobs',*sorted(apps)])

def test(name,body):
    return f'\npub fn test_at_products_{name}() -> bool:\n\tfacets no_gc, fuel\n'+body+'\n'

def replay(path,lit):
    rows=[r.split('\t') for r in Path('oracle/jobs.tsv').read_text().splitlines()]
    files=['vendor/base/007/text.lsrk','directory.lsrk']
    if path=='session.lsrk':
        import session
        return files+[path],session.tests(lit)
    if path=='inputs.lsrk': return [path],Path('oracle/inputs.lsrk').read_text()
    if path=='fixtures.lsrk':
        tests=Path('oracle/fixtures.lsrk').read_text()
        fixture=[row for row in rows if row[0]=='fixture']
        for i in range(0,len(fixture),8):
            group=fixture[i:i+8]
            values=b''.join(int(r[3]).to_bytes(2,'little') for r in group)
            tests+=test('fixture_'+str(i),'\treturn at_products_fixture_case(app: '+lit(group[0][1].encode())+', answers: '+lit(values)+')')
    elif path=='build.lsrk':
        files+=['entries.lsrk']
        tests=Path('oracle/build.lsrk').read_text()
        for action in range(12):
            values=bytes(int(r[3]) for r in rows if r[0]=='target' and int(r[1])==action)
            tests+=test('target_'+str(action),f'\treturn at_products_target_case(action: {action}, answers: {lit(values)})')
        values=bytes(int(r[2]) for r in rows if r[0]=='archive')
        tests+=test('archives','\treturn at_products_archives('+lit(values)+')')
        for i,(_,piece) in enumerate(r for r in rows if r[0]=='carrier'):
            tests+=test('carrier_'+str(i),f'\treturn at_products_carrier_case(i: {i}, expected: {lit(piece.encode())})')
        a,b,c=[r[1] for r in rows if r[0]=='prebuild']
        tests+=test('prebuild',f'\treturn at_prebuild(false)=={a} and at_prebuild(true)=={b} and at_prebuild_resident()=={c}')
    elif path=='identity.lsrk':
        tests=Path('oracle/identity.lsrk').read_text()
        for i,row in enumerate(r for r in rows if r[0]=='identity'):
            args=', '.join(k+': '+lit(v.encode()) for k,v in zip(['app','suffix','session','probe','name','identifier'],row[2:]))
            tests+=test('name_'+str(i),f'\treturn at_products_name_case(bits: {row[1]}, {args})')
        for _,action,bits,answer in (r for r in rows if r[0]=='output'):
            flags=[str(bool(int(bits)&k)).lower() for k in [1,2,4]]
            tests+=test(f'output_{action}_{bits}',f'\treturn at_products_output(action: {action}, resident: {flags[0]}, simulator: {flags[1]}, reference: {flags[2]})=={answer}')
    else: raise ValueError(path)
    return files+[path], tests
