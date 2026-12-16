"""Only field conversions. Use the frozen field order even for projections."""
from pathlib import Path
import json,sys
here=Path(__file__).resolve().parent
syntax=here.parents[2]
sys.path.insert(0,str(syntax/'walk/oracle/adapter'))
from project import types,pattern
kinds={20,24,*range(33,50),51,*range(54,60),75,*range(78,84),*range(100,107),116,117,118,119,13,14,15,52,53,71,72,73,74,76,77,132,133,134,141,142,143,144,156,164,165}
projections={20:{1,5,6,20,26}}
def generate(internal):
    pack=(here/'pack.rs').read_text()
    if not internal:
        pack=pack.replace('self.expression.map_or(0,|x|x.get())','0').replace('s.expression=std::num::NonZeroU32::new(a[4].try_into().unwrap());','')
    src=['use '+('crate' if internal else 'contract_syntax')+'::{*,anatomy::*,members::{Members,MembersLine,Splice},params::*,tool::*};use inline::Thunk;',pack]
    sys.path.insert(0,str(syntax/'normalize/oracle/adapter'))
    from ids import ids
    src.append(ids())
    src.append((here/'expanded.rs').read_text())
    schema={'115.0':[True]*13,'145.0':[True,True,True]}
    scalar={'bool','u32','u8','usize','f64','NonZeroU32'}
    for t in ['u32','u8','usize']:
        src.append('impl Wire for '+t+'{fn put(&self,_:&mut Doc)->u64{u64::from(u32::try_from(*self).unwrap())} fn get(_:&Doc,id:u64)->Self{id.try_into().unwrap()}}')
    for k,t in [(172,'Span'),(182,'Vec<Stmt>'),(185,'Vec<Node>'),(197,'String'),(194,'bool'),(0,'Expr'),(203,'Vec<Instance>'),(205,'Owner'),(207,'u32')]:
        left={205:'Expr',207:'Owner'}.get(k,'String')
        schema[f'{k}.0']=[True,k not in (194,207)]
        src.append(f'''impl Wire for ({left},{t}){{
        fn put(&self,d:&mut Doc)->u64{{let a=[self.0.put(d),self.1.put(d)];d.row({k},0,&a)}}
        fn get(d:&Doc,id:u64)->Self{{(d.get(d.at(id,0)),d.get(d.at(id,1)))}}}}''')
    for k,t in [(183,'Expr,String,Span'),(184,'String,Expr,Span')]:
        schema[f'{k}.0']=[True]*3
        src.append(f'''impl Wire for ({t}){{
        fn put(&self,d:&mut Doc)->u64{{let a=[self.0.put(d),self.1.put(d),self.2.put(d)];d.row({k},0,&a)}}
        fn get(d:&Doc,id:u64)->Self{{(d.get(d.at(id,0)),d.get(d.at(id,1)),d.get(d.at(id,2)))}}}}''')
    for k,key,t in [(176,'u32','u32'),(203,'String','Vec<Instance>'),(204,'String','(Expr,Owner)'),(206,'String','(Owner,u32)')]:
        schema[f'{k}.0']=[k!=176]*2
        src.append(f'''impl Wire for std::collections::BTreeMap<{key},{t}>{{
        fn put(&self,d:&mut Doc)->u64{{let ids:Vec<_>=self.iter().map(|(l,r)|{{let a=[l.put(d),r.put(d)];d.row({k},0,&a)}}).collect();d.row(1,0,&ids)}}
        fn get(d:&Doc,id:u64)->Self{{d.fields(id).iter().map(|&p|(d.get(d.at(p,0)),d.get(d.at(p,1)))).collect()}}}}''')
    for name,k,cases in types():
        if k not in kinds:continue
        enc=[];dec=[]
        unit=len(cases)>1 and all(not fs for _,fs in cases)
        if unit:scalar.add(name)
        for tag,(case,fs) in enumerate(cases):
            use=projections.get(k,set(range(len(fs))))
            put=[];get=[]
            schema[f'{k}.{tag}']=[t not in scalar and t not in ('BinOp','UnOp','OutcomeVariant') for f,t in fs]
            for i,(f,t) in enumerate(fs):
                v=f'fields[{i}]'
                if i not in use:put.append('0')
                elif t in ('Option<usize>','Option<u32>'):
                    wrap=199 if t=='Option<u32>' else 180
                    put.append(f'{f}.map_or(0,|n|d.row({wrap},0,&[u64::from(u32::try_from(n).unwrap())]))')
                    get.append(f'({v}!=0).then(||d.get(d.at({v},0)))')
                else:
                    put.append(f'{f}.put(d)')
                    get.append(f'd.get({v})')
            val=str(tag) if unit else '{let payload=['+','.join(put)+'];d.row('+str(k)+','+str(tag)+',&payload)}'
            enc.append(pattern(case,fs)+'=>'+val)
            obj=case
            if fs:
                if fs[0][0]=='arg0':obj+='('+','.join(get)+')'
                else:obj+='{'+','.join(f+':'+s for (f,_),s in zip(fs,get))+'}'
            dec.append(f'{tag}=>'+obj)
        tag='id' if unit else f'{{assert_eq!(d.0[id as usize],{k}); d.0[id as usize+1]}}'
        get='let fields=d.fields(id);' if not unit else ''
        get+='match '+tag+'{'+',\n'.join(dec)+',_=>unreachable!()}'
        if k in projections:get='unreachable!("input projection")'
        src.append(f'impl Wire for {name} {{ fn put(&self,d:&mut Doc)->u64{{match self{{'+',\n'.join(enc)+'}} fn get(d:&Doc,id:u64)->Self{'+get+'}}')
    Path("layout.json").write_text(json.dumps(schema))
    return '\n'.join(src)
if __name__=='__main__':Path('codec.rs').write_text(generate(False))

def publication():
    import marshal_ast
    # Reuse the normalize tree codec for all component descendants.
    marshal_ast.tuples.update({'(String, Vec<Instance>)':203,'(String, (Expr, Owner))':204,
        '(Expr, Owner)':205,'(String, (Owner, u32))':206,'(Owner, u32)':207})
    marshal_ast.pairs.update([203,204,206])
    # Use the same generator's field and pattern rules for the four extra records.
    result=[marshal_ast.generate(True),'use crate::inline::Thunk; use super::static_id;']
    for name,k,cases in types():
        if not 116<=k<=119:continue
        enc=[];dec=[]
        for tag,(case,fs) in enumerate(cases):
            fields=[marshal_ast.field(i,f,t) for i,(f,t) in enumerate(fs)]
            enc.append(pattern(case,fs)+'=>{let a=['+','.join(x for x,y in fields)+'];w.row('+str(k)+','+str(tag)+',&a)}')
            dec.append(str(tag)+'=>'+case+('{'+','.join(f+':'+r for (f,_),(_,r) in zip(fs,fields))+'}' if fs else ''))
        result.append('impl Wire for '+name+'{fn write(&self,w:&mut Input)->u64{match self{'+','.join(enc)+'}} fn read(d:&Output,id:u64)->Self{let (tag,a)=d.row(id,'+str(k)+');match tag{'+','.join(dec)+',_=>unreachable!()}}}')
    return '\n'.join(result)+ (here/'publication.rs').read_text()
