"""Replace selected method bodies only in the scratch workspace."""
import os
from pathlib import Path
source=Path(os.environ["S"])/'overlay/game/data/src'
def body(src,head,code):
    start=src.index('{',src.index(head))
    depth=1
    end=start+1
    while depth:
        depth+=(src[end]=='{')-(src[end]=='}')
        end+=1
    return src[:start]+'{\n'+code+'\n}'+src[end:]
p=source/'codec.rs'
s=p.read_text()
a=s.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Sip')
# Static derive tables require a const implementation. Make it private
# to schema calculation and replace the entire runtime implementation.
s=s[:a]+Path('oracle/adapter/sip.rs').read_text()+'\n#[allow(dead_code)] pub(crate) mod schema {\n'+s[a:]+'\n}\n'
s=s.replace('self.bytes.extend_from_slice(&v.to_le_bytes());','''
let at=self.bytes.len();
let size=std::mem::size_of::<$ty>();
self.bytes.resize(at+size,0);
assert_eq!(gd_ffi::gd_put(&mut self.bytes[at..],0,1+size.ilog2(),v as u64).unwrap(),crate::codec::index(size));''')
s=body(s,'pub fn $name(&mut self) -> Result<$ty','''
let size=std::mem::size_of::<$ty>();
let rest=self.rest();
let r=gd_ffi::gd_inspect(&rest[..size.min(rest.len())],1+size.ilog2(),0).unwrap();
if r.code!=0 {return Err(DecodeError::End{at:self.at+r.at as usize});}
self.at+=r.pos as usize;
Ok(r.ty as $ty)''')
s=body(s,'pub fn bool(&mut self, v: bool)','self.u8(v as u8);')
for n in [32,64]:
    s=body(s,f'pub fn f{n}(&mut self, v:',f'self.u{n}(gd_ffi::gd_canonical{n}(v.to_bits()).unwrap());')
p.write_text(s)
p=source/'shape.rs'
p.write_text(p.read_text().replace('DecodeError, Hasher, Reader','DecodeError, schema::Hasher, Reader'))
p=source/'lib.rs'
s=p.read_text()
s=s.replace("pub fn decimal(mut n:", "pub fn decimal(n:")
for name in ['decimal','signed','hex16']:
    s=body(s,f'pub fn {name}(',f'''let mut buf=[0;20];
let n=gd_ffi::gd_{name}(&mut buf,n).unwrap() as usize;
ascii(&buf[..n])''')
s=body(s,'pub fn text(','''let mut buf=vec![0;parts.iter().map(|x|x.len()).sum()];
let mut at=0;
for part in parts { at=gd_ffi::gd_text(&mut buf,at,part.as_bytes()).unwrap(); }
assert_eq!(at as usize,buf.len());
String::from_utf8(buf).unwrap()''')
s=body(s,'pub fn find(','''let p=gd_ffi::gd_find(text.as_bytes(),pattern.as_bytes()).unwrap();
(p!=u32::MAX).then_some(p as usize)''')
s=body(s,'pub fn replacen(','''let mut buf=vec![0;text.len().max(1)];
loop {
    let n=gd_ffi::gd_replacen(&mut buf,text.as_bytes(),from.as_bytes(),to.as_bytes(),count as u64).unwrap();
    if n!=u32::MAX {buf.truncate(n as usize);return String::from_utf8(buf).unwrap();}
    buf.resize(buf.len().checked_mul(2).unwrap(),0);
}''')
p.write_text(s)
p=source/'codec.rs'
p.write_text(body(p.read_text(),'pub fn len(&mut self, n:', 'self.u32(crate::codec::index(n));'))
p=source/'fixed.rs'
s=body(p.read_text(),'pub fn new(text:', '''const { assert!(N <= 255); }
let mut bytes=[0;N];
let r=gd_ffi::gd_fixed_str(&mut bytes,text.as_bytes()).unwrap();
if r.code!=0{return Err(DecodeError::TooLong{capacity:r.at as usize,len:r.why as usize});}
Ok(Self{len:r.pos as u8,bytes})''')
p.write_text(s)
p=source/'refusal.rs'
s=p.read_text()
for n in [32,64]:
    s=body(s,f'pub fn clamp_f{n}(',f'''let r=gd_ffi::gd_clamp{n}(x.to_bits(),lo.to_bits(),hi.to_bits()).unwrap();
if r.code!=0 {{clamp_f{n}_bounds(lo,hi);}}
f{n}::from_bits(r.bits as u{n})''')
p.write_text(s)
p=source/'codec.rs'
p.write_text(p.read_text()+Path('oracle/adapter/status.rs').read_text())
p=source/'migration.rs'
s=p.read_text()
p.write_text(s[:s.index('#[derive(Clone)]')]+Path('oracle/adapter/migration.rs').read_text()
             +s[s.index('/// Counts for a saved record'):s.index('impl LoadReport')]
             +s[s.index('#[cfg(all(test,'):])
p=source/'slots.rs'
s=p.read_text()
p.write_text(s[:s.index('/// Steps over one value of')].replace('CodecFault, ', '')+Path('oracle/adapter/slots.rs').read_text())
exec(Path('oracle/adapter/codec.py').read_text())
p=source/'lib.rs'
s=p.read_text()
s=body(s,'fn decode_list(r: &mut Reader) -> Result<Vec<u8>', '''let span=r.byte_list()?;
let mut value=vec![0;span.len()];
let n=gd_ffi::gd_append(&mut value,span,0).unwrap();
value.resize(n as usize,0);
Ok(value)''')
s=body(s,'fn grown(','''let n=crate::codec::index(r.count()?);
let start=r.position();
let mut at=0;
for i in 0.. {
    let pos=crate::codec::index(r.position()-start);
    let action=gd_ffi::gd_grown(n,i,at,pos,i!=0).unwrap();
    crate::codec::status_at(action,start)?;
    if action.written==0 {return Ok(())}
    at=pos;
    item(r)?;
}
unreachable!()''')
p.write_text(s)
p=source/'shape.rs'
s=p.read_text()
s=body(s,'pub fn encode(&self, w:', '''let nodes=Nodes::new(self);
    let mut dst=vec![0;nodes.refs.len()*18];
    let n=gd_ffi::gd_shape_encode(&nodes.words,0,&mut dst).unwrap();
    w.raw(&dst[..n as usize]);''')
s=body(s,'pub fn decode(r:', '''let mut words=vec![0;64];
    loop {
        let (lent,beyond)=crate::codec::window(r.rest());
        let result=gd_ffi::gd_shape_decode(lent,&mut words).unwrap();
        crate::codec::past(&result,beyond,r.rest().len())?;
        if result.code==8 {words.resize(words.len()*2,0); continue}
        complete(r,result)?;
        return Ok(Nodes::get(&words,0))
    }''')
s=body(s,'pub fn least(&self)', 'gd_ffi::gd_measure(&mut Nodes::new(self).words).unwrap()')
s=body(s,'pub fn skip(&self, r:', '''let mut nodes=Nodes::new(self);
    gd_ffi::gd_measure(&mut nodes.words).unwrap();
    let (lent,beyond)=crate::codec::window(r.rest());
    let result=gd_ffi::gd_skip_value(&nodes.words,lent,r.fault() as u32,&mut vec![0;3*nodes.refs.len()]).unwrap();
    crate::codec::past(&result,beyond,r.rest().len())?;
    complete(r,result)''')
s=body(s,'pub fn evolved(','''let old=Nodes::new(self);
    let now=Nodes::new(current);
    let mut mapping=vec![0;old.refs.len()];
    let evolved=gd_ffi::gd_evolved(&old.words,&now.words,&now.retired,&mut mapping,ty).unwrap();
    let mut order=vec![0;old.refs.len()];
    let closed=gd_ffi::gd_plan_order(&old.words,evolved.reads,&mut order).unwrap();
    let mut entries=vec![0;2*old.refs.len()];
    for &p in &order[..closed as usize]{
        let plan=gd_ffi::gd_wire_plan(&old.words,&now.words,&mapping,p,&mut entries).unwrap();
        crate::codec::status(plan)?;
        if plan.written!=0 {
            let fields:Vec<_>=entries.chunks_exact(2).take(plan.reads as usize).map(|pair|WireField{tag:pair[0],skip:old.refs.get(pair[1] as usize).copied().flatten().cloned()}).collect();
            wire.record_fields(plan.ty,&fields)?;
        }
    }
    crate::codec::status(evolved)''')
s=body(s,'pub fn path_names(&self','''let nodes=Nodes::new(self);
        let mut names=Vec::new();
        shape_names(self,&mut names,"");
        // K gives the text's length; a short buffer is grown once to it.
        let mut dst=vec![0;64];
        let mut n=gd_ffi::gd_path_names(&nodes.words,&names,path,&mut dst).unwrap();
        if n!=u32::MAX && n as usize>dst.len() {
            dst=vec![0;n as usize];
            n=gd_ffi::gd_path_names(&nodes.words,&names,path,&mut dst).unwrap();
        }
        assert!(n!=u32::MAX,"a path's text is limited to u32::MAX bytes");
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()''')
s=s[:s.index('fn encode_fields(')]+s[s.index('fn label('):]
s=s[:s.index('    fn within(')]+s[s.index('    /// Checks that a value saved'):]
s=s[:s.index('    fn skip_many(')]+s[s.index('    /// The fewest bytes'):]
p.write_text(s+Path('oracle/adapter/shape.rs').read_text())

p=source/'fixed.rs'
s=body(p.read_text(),'pub fn push(','''let action=gd_ffi::gd_seq_op(self.len,crate::codec::index(N),1).unwrap();
crate::codec::status(action)?;
self.items[action.reads as usize]=item;
self.len=action.pos;
Ok(())''')
s=body(s,'pub fn pop(','''let action=gd_ffi::gd_seq_op(self.len,crate::codec::index(N),0).unwrap();
self.len=action.pos;
(action.written!=0).then(||std::mem::take(&mut self.items[action.reads as usize]))''')
s=body(s,'pub fn clear(','''let a=gd_ffi::gd_seq_op(self.len,crate::codec::index(N),2).unwrap();
for _ in 0..a.written { self.pop(); }''')
guard='''let len = r.u32()? as usize;
        if len > N {
            return Err(DecodeError::TooLong { capacity: N, len });
        }'''
assert s.count(guard)==2
s=s.replace(guard,'''let len=r.u32()?;
crate::codec::status(gd_ffi::gd_capacity(len,crate::codec::index(N)).unwrap())?;''')
p.write_text(s)

p=source/'refusal.rs'
s=p.read_text()
p.write_text(s[:s.index('impl Refusal {')]+Path('oracle/adapter/refusal.rs').read_text()+s[s.index('/// Raises a typed refusal'):])

p=source/'index.rs'
s=p.read_text().replace('pairs: Vec<(u64, u32)>, destination:', 'order:Vec<u32>, pairs: Vec<(u64, u32)>, destination:')
s=body(s,'fn finish_sort(','''let rev = scratch.fault() == SortFault::ReverseEqual;
scratch.order.resize(len,0);
scratch.destination.resize(len,0);
let mut state=gd_ffi::GDOrder::default();
let mut answer=0;
loop {
    state=gd_ffi::gd_sort_step(&state,&mut scratch.order,&mut scratch.destination,crate::codec::index(len),answer,rev).unwrap();
    if state.request==2 { break; }
    assert_eq!(state.request,1);
    let (i,j)=(state.left,state.right);
    let value=match &mut cmp {
        Some(f)=>f(i,j),
        None=>scratch.pairs[i as usize].0.cmp(&scratch.pairs[j as usize].0)
    };
    answer=match value{Ordering::Less=>0,Ordering::Equal=>1,Ordering::Greater=>2};
}''')
s=body(s,'fn apply_permutation(','''let mut at=0;
let n=crate::codec::index(dest.len());
loop {
    let action=gd_ffi::gd_swap_next(dest,n,at).unwrap();
    if action==u64::MAX { break; }
    at=(action>>32) as u32;
    swap(at as usize,action as u32 as usize);
}''')
p.write_text(s)
