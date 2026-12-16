from pathlib import Path
import shutil
here=Path(__file__).parent
def install(lower,bindings="cl_ffi"):
    path=lower/'theme/inherit.rs'
    original=path.read_text()
    path.write_text((here/'inherit.rs').read_text()+'\n'+original[original.index('#[cfg(test)]\nmod tests'):])
    shutil.copyfile(here/'control_roles.rs',lower/'control_roles.rs')
    shutil.copyfile(here/'view.rs',lower/'dr_view.rs')
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod dr_view;\n')
        f.write(f'extern crate {bindings} as dr_ffi;\n')
    path=lower/'theme/rows.rs'
    raw=path.read_text()
    # Copy declarations, imports and the unchanged test module only.
    def keep(start,end):
        return raw[raw.index(start):raw.index(end,raw.index(start))]
    decls='\n'.join([keep('//! The design server','impl Left {'),
        keep('/// A literal row,','impl Typing {'),
        keep('/// What lowering judges','impl Declared {'),
        keep('/// Where a literal is written','impl Place {'),
        keep('/// A row the retention build','/// Each of `rows`')])
    assert 'fn ' not in decls
    path.write_text(decls+'\n'+document()+'\n'+(here/'tape.rs').read_text()+'\n'+(here/'unify.rs').read_text()+'\n'+(here/'retention.rs').read_text()+'\n'+(here/'answers.rs').read_text()+'\n'+(here/'preview.rs').read_text()+'\n'+(here/'query.rs').read_text()+'\n'+raw[raw.index('#[cfg(test)]\nmod tests'):])


def document():
    # Generate only the write half of syntax/tree's codec against the
    # parent's pinned schema. The original owner supplies the return loans.
    import re
    schema=(here.parents[2]/'vendor/contract/syntax/shared.lsrk').read_text()
    needed={36,37,38,48,55,56,57,58,59,78,79,80,81}
    out=['mod authored {',(here/'document.rs').read_text()]
    pattern=r'^(sum|record) Cs(\w+):  // type (\d+)\n((?:  .*\n)+)'
    for form,name,kind,body in re.findall(pattern,schema,re.M):
        if int(kind) not in needed:continue
        needed.remove(int(kind))
        if form=='record':
            cases=[('Self',[s.strip().split(':')[0] for s in body.splitlines()])]
        else:
            cases=[]
            for line in body.splitlines():
                tag,_,sig=line.strip().partition('  // ')
                cases.append(('Self::'+tag,[arg.split()[0] for arg in sig.split(', ')] if sig else []))
        arms=[]
        for i,(tag,fields) in enumerate(cases):
            if not fields:
                arms.append(f'{tag}=>{i}')
                continue
            left,right='()' if fields[0]=='arg0' else '{}'
            values=','.join(f+'.write(w)' for f in fields)
            args=tag+left+','.join(fields)+right
            arms.append(f'{args}=>{{let cells=[{values}];w.row({kind},{i},&cells)}}')
        out.append('impl Wire for '+name+' {fn write(&self,w:&mut Input)->u64{let _=&w;match self{'+','.join(arms)+'}}}')
    assert not needed,needed
    return '\n'.join(out+['}'])
