"""Capture the original grid positioning calls in a disposable copy and replay K."""
import hashlib,json,os,re,shutil,sys
from pathlib import Path
from collections import Counter
sys.path.insert(0,str(Path('oracle').resolve()))
import check,groups
from check import evidence,laser,root,run,rust,work
from replay import literal
group=Path('position')
oracle=group/'oracle'
vectors=oracle/'vectors.tsv'

def instrument(src):
    path=src/'position.rs'
    x=path.read_text().replace('fn offset(self, axis:', 'fn stock_offset(self, axis:')
    for name in ['static_entry','needs_intrinsic','shrink','offset']:
        x=x.replace('pub fn '+name+'(', 'pub fn stock_'+name+'(')
    x=x.replace('        let container = ctx.tree.style(ctx.node);', '        let mut header=pos_header(ctx,parent,size,node,inherited,establishes,track_edges).to_vec();\n        let container = ctx.tree.style(ctx.node);')
    x=x.replace('        let credit = style.inset_credit;', '        let original_insets=phys_insets;\n        let credit = style.inset_credit;')
    x=x.replace('        for child_axis in 0..2 {','        let mut offers=[[0i64;10];2];\n        for child_axis in 0..2 {')
    x=x.replace('            let a = axes[grid_axis];','            let a = axes[grid_axis];\n            offers[child_axis]=pos_style(style,child_axis,grid_axis,space.fixed[0].is_some());')
    x=x.replace('                room = (offer -', '                offers[child_axis][6]=1;offers[child_axis][7]=raw(offer);\n                room = (offer -')
    x=x.replace('        Ok(Self {','        let output=Self {')
    x=x.replace('            containing,\n        })', r'''            containing,
        };
        header.extend(pos_edges(container,style,original_insets,resolved_margins));
        emit(2,&header,&output.state());
        for (i,mut offer) in offers.into_iter().enumerate(){
            offer[8]=1;
            let mut request=output.state();
            request.extend([i as i64,(i^(orthogonal as usize)) as i64,inherited.is_some() as i64]);
            request.extend(offer);
            let Available::Definite(value)=output.space.available[i] else{unreachable!()};
            emit(7,&request,&[raw(value),if output.space.fixed[i].is_some(){2}else{4}]);
        }
        Ok(output)''')
    path.write_text(x+'\n'+(oracle/'inputs.rs').read_text()+(oracle/'harvest.rs').read_text()+(oracle/'cases.rs').read_text())

def compare(abi,src,flags,stock):
    from install import install
    native=work/'libgd_native.rlib'
    (abi/'lib.rs').write_text('pub mod position;\n')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'lib.rs','-Lnative='+str(abi),'-lstatic=position','-o',native,cwd=rust)
    install(work)
    with (src/'position.rs').open('a') as f:
        f.write('\n'+(oracle/'cases.rs').read_text())
    lib=(rust/'layout/grid/src/lib.rs').read_text()+'\nfn main(){position::more();}\n'
    (src/'lib.rs').write_text(lib)
    run('rustc',src/'lib.rs',*flags,'--extern=gd_native='+str(native),'-o',work/'adapter',cwd=rust)
    actual=run(work/'adapter').splitlines()
    expected=[s for s in stock if s.startswith('capture ')]
    assert len(actual)==len(expected)==216
    for i,(a,b) in enumerate(zip(actual,expected)):
        assert a==b,(i,a,b)
    evidence['adapter_rows']=len(actual)
    print('Position adapter',len(actual),flush=True)

def harvest(abi=None):
    flags=check.harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    raw=(rust/'layout/grid/tests/grid_solver.rs').read_text().split('#[path =')[0]
    tests=raw.replace('use exact_layout_grid::*;', 'use crate::*;')
    cases=re.findall(r'#\[test\]\n(?:#\[ignore[^\n]+\n)?fn (\w+)\(',tests)
    assert len(cases)==raw.count('#[test]') and cases
    body=re.sub(r'#\[test\]\n(?:#\[ignore[^\n]+\n)?fn ', 'pub fn ',tests)
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod cases {\n'+body+'\n}\n')
        f.write('fn main(){\n'+''.join('cases::'+name+'();\n' for name in cases)+'println!("extra");position::extra();\n}\n')
    instrument(src)
    run('rustc',src/'lib.rs',*flags,'-o',work/'harvest',cwd=rust)
    rows=run(work/'harvest').splitlines()
    if abi: compare(abi,src,flags,rows)
    rows=[s[6:] if s.startswith('gdrow ') else s for s in rows if s=='extra' or s.startswith('gdrow ')]
    index=rows.index('extra')
    assert index>0
    rows.pop(index)
    extra=len(rows)-index
    rows=list(dict.fromkeys(rows))
    assert all(re.fullmatch(r'\d+\t[0-9a-f]+',row) for row in rows)
    evidence['harvest']=dict(cases=cases,calls=index,extra=extra,distinct=len(rows),
        kinds=Counter(r.split('\t')[0] for r in rows))
    vectors.write_text('\n'.join(rows)+'\n')
    print('Position rows',index,extra,len(rows),evidence['harvest']['kinds'],flush=True)
    return rows

def source():
    return groups.position_source()

def build():
    abi=work/'abi'
    abi.mkdir()
    src=work/'position.lsrk'
    src.write_text(source())
    result=json.loads(run(laser,'build',src,'--lean','--release','--emit-abi',abi,'--static-lib',abi/'libposition.a','--json'))
    assert result['ok'] and result['verification_mode']=='lean4'
    evidence['rung1']=dict(approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'],
                           source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    if 'GRID_STAGE' in os.environ:
        for f in ['libposition.a','position.rs']:
            shutil.copyfile(abi/f,Path(os.environ['GRID_STAGE'])/f)
    return abi

def replay(rows):
    cases={}
    for row in rows:
        op,raw=row.split('\t')
        cases.setdefault(op,[]).append('\tif gd_position_replay('+literal(raw)+')!=1: return false')
    tests={}
    for op,lines in cases.items():
        tests[op]=[f'pub fn test_gd_position_{op}_{i}() -> bool:\n\tfacets fuel\n'+'\n'.join(lines[i:i+20])+'\n\treturn true\n' for i in range(0,len(lines),20)]
    return tests

def check_rows(rows):
    src=work/'replay.lsrk'
    tests=replay(rows)
    helper=(oracle/'replay.lsrk').read_text()
    src.write_text(source()+'\n'+helper+'\n'.join(s for items in tests.values() for s in items))
    result=json.loads(run(laser,'test',src,'--json'))
    print(result,flush=True)
    assert result['ok'] and result['passed']==sum(map(len,tests.values()))+helper.count('pub fn test_gd_')
    return result,tests,helper

def main():
    mode=sys.argv[1:]
    if mode==['harvest']: return harvest()
    if mode==['replay']:
        check_rows(vectors.read_text().splitlines())
        return
    abi=build()
    if mode==['build']: return
    if mode==['compare']: return harvest(abi)
    if mode==['bench']:
        from measure import benchmark
        return benchmark(abi)
    assert not mode,mode
    rows=harvest(abi)
    res,tests,helper=check_rows(rows)
    src=work/'portable.lsrk'
    prod=source()
    src.write_text(prod+'\n'+helper)
    wasm=work/'position.wasm'
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',wasm)
    count=int(run('node',oracle/'wasm.js',wasm))
    assert count==len(rows)
    rejected=[]
    for row in (oracle/'mutations.tsv').read_text().splitlines():
        op,old,new=row.split('\t')
        assert prod.count(old)==1,row
        src.write_text(prod.replace(old,new)+'\n'+helper+'\n'.join(tests[op]))
        print('Checking',old,flush=True)
        raw=run(laser,'test',src,'--json',reject=True)
        assert json.loads(raw)['failed']>0,row
        rejected.append(row)
    evidence['rung2']=dict(vectors=len(rows),tests=res['passed'],arms=res['arms'],wasm=count,
        rejected=rejected,vector_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    evidence['rung3']='See ../evidence.json for the combined overlay'
    (group/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
