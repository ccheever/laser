from pathlib import Path
import re, shutil

def stage(root):
    for src in Path('vendor/base').glob('*.lsrk'):
        shutil.copyfile(src,root/src.name)
    lines=(Path('fixture.lsrk').read_text()+'\n'+Path('debug.lsrk').read_text()).splitlines()
    imports={}
    body=[]
    for line in lines:
        if line.startswith('from '):
            module,names=line.split(' import ')
            imports.setdefault(module,[]).extend(names.split(', '))
        else: body.append(line)
    headers=[m+' import '+', '.join(names) for m,names in imports.items()]
    (root/'fixture.lsrk').write_text('\n'.join(headers+body)+'\n')

def build(root,laser,run):
    stage(root)
    result=run(laser,'build',root/'fixture.lsrk','--release','--lean','--emit-abi',root/'fixture_abi',
               '--static-lib',root/'libfixture.a')
    a,b=map(int,re.search(r'LEAN (\d+)/(\d+)',result).groups())
    return dict(approved=a,total=b,residual=b-a)

def literal(value):
    if value=='-': return 'b""'
    return 'b"'+''.join('\\x'+value[i:i+2] for i in range(0,len(value),2))+'"'

def cases():
    result=''
    for i,line in enumerate(Path('oracle/fixture.tsv').read_text().splitlines()):
        src,count,*fields=line.split()
        n=len(src)//2
        body=['facets fuel',f'var data: FixedArray[u8,{n}]=fixed_new()',
              f'var rows: FixedArray[u32,{n+6}]=fixed_new()',
              f'let count=ai_fixture(s: {literal(src)}, edit rows: rows.as_mut_slice(), edit data: data.as_mut_slice())',
              f'if count!={count}: return false']
        for j,field in enumerate(fields):
            body.append(f'if rows[{2*j+1}]!={len(field)//2}: return false')
            body.append(f'if not data.as_slice().eq_at(rows[{2*j}],{literal(field)}): return false')
        result+=f'pub fn test_ai_fixture_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n\treturn true\n'
    for i,line in enumerate(Path('oracle/debug.tsv').read_text().splitlines()):
        ticket,session,generation,owner,kind,forced,text,ends,body,expected=line.split()
        offsets=ends.split(',')
        n=len(expected)//2
        r=['facets fuel',f'var dst: FixedArray[u8,{n}]=fixed_new()',f'var ends: FixedArray[u32,{len(offsets)}]=fixed_new()']
        for j,offset in enumerate(offsets): r.append(f'ends[{j}]={offset}')
        call=f'ai_debug(ticket: {ticket}, session: {session}, generation: {generation}, owner: {owner}, kind: {kind}, forced: {forced}, text: {literal(text)}, ends: ends.as_slice(), body: {literal(body)}, edit dst: dst.as_mut_slice()'
        r.append(f'if {call}.take_mut({n-1}))!=-1: return false')
        r.append(f'if {call})!={n}: return false')
        r.append(f'return dst.as_slice().eq_at(0,{literal(expected)})')
        result+=f'pub fn test_ai_debug_{i}() -> bool:\n\t'+'\n\t'.join(r)+'\n'
    return result+'''pub fn test_ai_need_space() -> bool:
	facets fuel
	var data: FixedArray[u8,4]=fixed_new()
	var rows: FixedArray[u32,5]=fixed_new()
	if ai_fixture(s: b"[{}]", edit rows: rows.as_mut_slice(), edit data: data.as_mut_slice())!=-1: return false
	return ai_fixture(s: b"[]", edit rows: rows.as_mut_slice(), edit data: data.as_mut_slice().take_mut(1))==-1
'''

def replay(root,laser,run,mutating=False):
    stage(root)
    src=root/'fixture_cases.lsrk'
    tests=cases()
    src.write_text((root/'fixture.lsrk').read_text()+'\n'+tests)
    n=tests.count('pub fn test_')
    if not mutating:
        output=run(laser,'test',src)
        print(output,flush=True)
        assert f'{n}/{n} passed' in output
    wasm=root/'fixture.wasm'
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm)
    count=int(run('node','oracle/wasm.js',wasm).split()[0])
    assert count==n
    return dict(three_arm=n,wasm=count)

def prepare(tree,root):
    src=(tree/'apple/inputs/worker_carrier.rs').read_text()
    (root/'parse.rs').write_text(re.search(r'fn parse_fixture_rows.*?\n}',src,re.S)[0])
    shutil.copyfile('oracle/fixture.rs',root/'query.rs')
    shutil.copyfile('oracle/debug.rs',root/'debug.rs')
    expr=re.search(r'let value = (serde_json::json!.*?\.to_string\(\));',src,re.S)[1]
    (root/'debug_expression.rs').write_text(expr.replace("w.capability.info","w.info"))

def compare(tree,root,run,flags,libs):
    prepare(tree,root)
    run('rustc','--extern','exact_model='+libs['exact_model'],'--edition=2021','--cfg','linked','-O',root/'query.rs','-L',root,
        '-lstatic=fixture','-lstatic=inputs',*flags,'--extern','serde_json='+libs['serde_json'],
        '--extern','exact_engine_api='+libs['exact_engine_api'],'--extern','exact_loader='+libs['exact_loader'],
        '-o',root/'query')
    assert run(root/'query','debug')==Path('oracle/debug.tsv').read_text()
    assert run(root/'query','0')==Path('oracle/fixture.tsv').read_text()
    total,valid,offsets=map(int,run(root/'query','1000000').split())
    assert total>=1000000 and offsets>=1000000
    return dict(documents=total,accepted=valid,field=offsets,image=offsets)
