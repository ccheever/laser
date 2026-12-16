"""Only field conversions. Use the frozen field order even for projections."""
from pathlib import Path
import json,sys
here=Path(__file__).resolve().parent
syntax=here.parents[2]
sys.path.insert(0,str(syntax/'walk/oracle/adapter'))
from project import types,pattern
kinds={20,24,*range(33,50),51,*range(54,60),75,*range(78,84),*range(100,107),116,117,118}
projections={20:{1,5,6,20,26},39:{0,1,2,3,4,5,7,8,9,10,16,20}}
def generate(internal):
    pack=(here/'pack.rs').read_text()
    if not internal:
        pack=pack.replace('self.expression.map_or(0,|x|x.get())','0').replace('s.expression=std::num::NonZeroU32::new(a[4] as u32);','')
    src=['use '+('crate' if internal else 'contract_syntax')+'::*;use inline::Thunk;',pack]
    sys.path.insert(0,str(syntax/'normalize/oracle/adapter'))
    from ids import ids
    src.append(ids())
    schema={'145.0':[True,True,True]}
    scalar={'bool','u32','u8','usize','f64','NonZeroU32'}
    for t in ['u32','u8','usize']:
        src.append('impl Wire for '+t+'{fn put(&self,_:&mut Doc)->u64{*self as u64} fn get(_:&Doc,id:u64)->Self{id.try_into().unwrap()}}')
    for k,t in [(172,'Span'),(182,'Vec<Stmt>'),(185,'Vec<Node>'),(197,'String')]:
        schema[f'{k}.0']=[True,True]
        src.append(f'''impl Wire for (String,{t}){{
        fn put(&self,d:&mut Doc)->u64{{let a=[self.0.put(d),self.1.put(d)];d.row({k},0,&a)}}
        fn get(d:&Doc,id:u64)->Self{{(d.get(d.at(id,0)),d.get(d.at(id,1)))}}}}''')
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
                elif t=='Option<usize>':
                    put.append(f'{f}.map_or(0,|n|d.row(180,0,&[n as u64]))')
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
