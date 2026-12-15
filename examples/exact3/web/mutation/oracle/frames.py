"""Additional script vectors with controlled projection and owner inputs."""
import os,shutil,json
from pathlib import Path

path=Path('oracle/frames.tsv')

def harvest(work,run,refresh=False):
    src=(Path(os.environ['RUST_TREE'])/'web/src/mutation.rs').read_text()
    def piece(begin,end,after=0):
        i=src.index(begin,after)
        return src[i:src.index(end,i)]
    cuts={
        'slot-values':piece('    let values = (0..reached.len())','    if crate::resource::sources::extended(plan)'),
        'slot-declaration':piece('        let declaration = format!("let s','    }\n    let initializers'),
        'activation':piece('    if plan.facts.tx_split {','    if census.split_regions {',src.index('    let head_length = head.len()'))+
                     piece('    page.edit_activation = edit_tables.map','    crate::admission::auth::runtime'),
    }
    for file,body in cuts.items():
        (work/(file+'.rs')).write_text('{\n'+body+'}\n')
    shutil.copy('oracle/frames.rs',work)
    run('rustc','--edition=2021','-O',work/'frames.rs','-o',work/'frames')
    rows=run(work/'frames')
    if refresh:path.write_text(rows)
    assert path.read_text()==rows
    return len(rows.splitlines())

def tests(lit):
    out=[]
    for i,line in enumerate(path.read_text().splitlines()):
        op,*values,want=line.split('\t')
        size=len(want.encode())
        body=['facets fuel',f'var buf: FixedArray[u8, {size}]=fixed_new()']
        check=''
        if op=='slots':
            args=[]
            for label,raw in zip(('reached','slots'),values):
                ids=json.loads(raw)
                body.append(f'var {label}: FixedArray[u32, {max(1,len(ids))}]=fixed_new()')
                body.extend(f'{label}[{j}]={v}' for j,v in enumerate(ids))
                args.append(f'{label}: {label}.as_slice().take({len(ids)})')
        elif op=='declare':
            index,resumed,init=values
            args=[f'index: {index}',f'init: {lit(init)}',f'resumed: {resumed}']
        else:
            assert op=='emit'
            split,view,begin,end,a,b=values
            body.append('var offsets: FixedArray[u32, 2]=fixed_new()')
            args=['head: '+lit('𝄞'),'view: '+lit(view),'tail: '+lit('aéz'),f'split: {split}',f'begin: {begin}',f'end: {end}','edit offsets: offsets.as_mut_slice()']
            check=f' and offsets[0]=={a} and offsets[1]=={b}'
        args.append('edit dst: buf.as_mut_slice()')
        body.append('let n=web_mutation_'+op+'('+', '.join(args)+')')
        body.append(f'return n=={size} and buf.as_slice().eq_at(0, {lit(want)})'+check)
        out.append(f'pub fn test_web_mutation_frame_{i}() -> bool:\n\t'+'\n\t'.join(body)+'\n')
    return '\n'.join(out)
