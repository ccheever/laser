"""Generate only marshalling code from the lead schema, in scratch."""
from pathlib import Path
import re,sys
here=Path(__file__).resolve().parent
syntax=here.parents[2]
sys.path.insert(0,str(syntax/"walk/oracle/adapter"))
from project import types,pattern
tuples={name:int(k) for k,name in re.findall(r'^// (\d+) (\(.*\))$',(syntax/'tree/schema.lsrk').read_text(),re.M)}
pairs={173,174,175,177,186,187,188,189,190,191,192,193}
boxed={"Option<usize>":180,"Option<f64>":179,"Option<FetchFailure>":198,"Option<u32>":199,"Option<u16>":200}
def field(i,f,t):
    v=f'a[{i}]'
    if t in boxed:
        k=boxed[t]
        return (f'{f}.as_ref().map_or(NIL,|x|{{let n=x.write(w);w.row({k},0,&[n])}})',
                f'({v}!=NIL).then(||Wire::read(d,d.row({v},{k}).1[0]))')
    if t=='Vec<f64>':
        return (f'{{let ids={f}.iter().map(|x|{{let bits=x.to_bits();u32::try_from(w.row(179,0,&[bits])).unwrap()}}).collect::<Vec<_>>();w.items.extend(ids);w.range(1,{f}.len())}}',
                f'd.edges[d.range({v})].iter().map(|&x|f64::from_bits(d.row(x as u64,179).1[0])).collect()')
    return f'{f}.write(w)',f'Wire::read(d,{v})'
def generate(internal):
    wire=(syntax/'tree/oracle/adapter/wire.rs').read_text()
    wire=wire[:wire.index("impl Wire for usize")]
    # Stop assigning indices before any word count can overflow. The
    # sentinel is sticky and invoke rejects it before materializing the store.
    for marker,guard in [
        ("self.ops\n            .extend", "if self.nr>=u32::MAX/4 {self.nr=u32::MAX;return 0;}"),
        ("self.ops.extend", "if self.np>=u32::MAX/2 || n>u32::MAX as usize {self.np=u32::MAX;return 0;}"),
        ("w.bytes.extend", "if self.len()>(u32::MAX as usize).saturating_sub(w.bytes.len()) {w.np=u32::MAX;return 0;}"),
    ]:
        assert wire.count(marker)==1
        wire=wire.replace(marker,guard+'\n        '+marker)
    imports='crate' if internal else 'contract_syntax'
    code=[f'use {imports}::{{*,anatomy::*,members::{{Members,MembersLine,Splice,Deferred}},params::*,tool::*}};',wire,(here/'types.rs').read_text()]
    occ='self.expression.map_or(0,|x|x.get())' if internal else '0'
    expr='s.expression=std::num::NonZeroU32::new(u32::try_from(a[4]).unwrap());' if internal else ''
    code.append(f'''
impl Wire for Span {{
 fn write(&self,w:&mut Input)->u64{{w.row(2,0,&[self.line,self.col,self.end_col,self.source_id,{occ}].map(u64::from))}}
 fn read(d:&Output,id:u64)->Self{{let a=d.row(id,2).1;let mut s=Span::at(u32::try_from(a[0]).unwrap(),u32::try_from(a[1]).unwrap(),u32::try_from(a[2]).unwrap(),u32::try_from(a[3]).unwrap());{expr}s}}
}}''')
    for ty,k in tuples.items():
        if k in (175,181,186):continue
        if k in pairs:
            ty='BTreeMap<'+ty[1:-1]+'>'
            code.append(f'''impl Wire for {ty}{{
 fn write(&self,w:&mut Input)->u64{{
  let ids=self.iter().map(|(k,v)|{{let a=[k.write(w),v.write(w)];u32::try_from(w.row({k},0,&a)).unwrap()}}).collect::<Vec<_>>();
  w.items.extend(ids);w.range(1,self.len())
 }}
 fn read(d:&Output,id:u64)->Self{{
  let mut m=Self::new();
  for &p in &d.edges[d.range(id)]{{let a=d.row(p.into(),{k}).1;
   let key=Wire::read(d,a[0]);assert!(m.last_key_value().is_none_or(|(x,_)|x<&key));
   m.insert(key,Wire::read(d,a[1]));}}m
 }}
}}''')
        else:
            n=3 if k in (183,184) else 2
            enc=','.join(f'self.{i}.write(w)' for i in range(n))
            dec=','.join(f'Wire::read(d,a[{i}])' for i in range(n))
            code.append(f'''impl Wire for {ty}{{
 fn write(&self,w:&mut Input)->u64{{let a=[{enc}];w.row({k},0,&a)}}
 fn read(d:&Output,id:u64)->Self{{let a=d.row(id,{k}).1;({dec})}}
}}''')
    for name,k,cases in types():
        if k not in {*range(13,110),*range(132,137),*range(138,146),*range(156,166)} or k in (16,17,18,50,60):continue
        unit=len(cases)>1 and not any(fs for _,fs in cases)
        enc=[];dec=[]
        for tag,(case,fs) in enumerate(cases):
            bind=pattern(case,fs)
            if unit or not fs:
                val=str(tag) if unit else f'w.row({k},{tag},&[])'
                obj=case
            else:
                writes,reads=zip(*(field(i,f,t) for i,(f,t) in enumerate(fs)))
                val='{let a=['+','.join(writes)+'];w.row('+str(k)+','+str(tag)+',&a)}'
                obj=case+'('+','.join(reads)+')' if fs[0][0]=='arg0' else case+'{'+','.join(f+':'+r for (f,t),r in zip(fs,reads))+'}'
            enc.append(bind+'=>'+val)
            dec.append(str(tag)+'=>'+obj)
        head='let tag=id;' if unit else f'let (tag,a)=d.row(id,{k});'
        code.append('impl Wire for '+name+'{fn write(&self,w:&mut Input)->u64{match self{'+',\n'.join(enc)+'}}\nfn read(d:&Output,id:u64)->Self{'+head+'match tag{'+',\n'.join(dec)+',_=>unreachable!()}}}')
    return '\n'.join(code)
if __name__=='__main__':
    from ids import ids
    Path('codec.rs').write_text(generate(False)+ids()+(here/'wire_io.rs').read_text())
