include!(concat!(env!("S"), "/abi/op.rs"));
use exact_operation::form::{Form, Kind, Refusal, Type};
use std::sync::atomic::{AtomicUsize, Ordering};
pub static FORMS: AtomicUsize=AtomicUsize::new(0);
fn ty(t:Type)->u64{match t{Type::Text=>1,Type::Int=>2,Type::Bool=>3}}
fn error(r: Refusal)->u64{
    use Kind::*;
    let kind=match r.kind{
        Magic=>1,Digest=>2,Header=>3,Encoding=>4,TrailingBytes=>5,
        Limit{what,found,bound}=>6|((what as u64+1)<<16)|((bound as u64)<<20)|((found as u64)<<32),
        Param=>7,Code=>8,UnboundSlot=>9,Collection=>10,Arity=>11,EmptySet=>12,FieldOrder=>13,SlotOrder=>14,ReadAfterSet=>15,StackUnderflow=>16,StackNotEmpty=>17,Operand{expected,found}=>18|(ty(expected)<<20)|(ty(found)<<32),
    };
    kind|(r.at.map_or(0,|x| x as u64+1)<<8)
}

fn literal(data:&[u8])->String{
    data.iter().map(|x| format!("\\x{x:02x}")).collect()
}
pub fn record(line:impl FnOnce()->String, limit:usize){
    use std::io::Write;
    thread_local!{static COUNT:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
    if COUNT.get()>=limit{return}
    COUNT.set(COUNT.get()+1);
    let old=crate::ALLOCATIONS.replace(None);
    let t=std::thread::current();
    let name=t.name().unwrap().replace("::","_");
    let path=format!("{}/cases/{}",env!("S"),name);
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"{}",line()).unwrap();
    crate::ALLOCATIONS.set(old);
}
pub fn decode(data:&[u8])->Result<Form<'_>,Refusal>{
    let f=Form::decode(data);
    let expected=f.as_ref().err().map_or(0,|r|error(*r));
    let got=ffi::op_finish(data).unwrap();
    assert_eq!(got,expected,"{data:?} {f:?}");
    let mut dst=[0xa5;24900];
    assert_eq!(ffi::op_rebuild(data,&mut dst).unwrap(),expected);
    if expected==0{assert_eq!(data,&dst[..data.len()]);}
    FORMS.fetch_add(1,Ordering::Relaxed);
    record(||format!("if not op_check_form(data: b\"{}\", want: {expected}): return false",literal(data)),64);
    f
}

use exact_operation::{Reads,Held,Value,Verdict,Evaluation,CommitReceipt,DelegationPolicy,EffectCeiling,DelegationDenial,DryRun,EffectClass, ReceiptCheck};
use std::cell::RefCell;
pub static RUNS:AtomicUsize=AtomicUsize::new(0);
type Entry<'a,T>=(u16,Vec<Value<'a>>,Option<Held<Option<T>>>,Vec<(u32,Option<Value<'a>>)>);
struct Tap<'a,'s,R:Reads<'a>>(&'s R,RefCell<Vec<Entry<'a,R::Row>>>);

impl<'a,R:Reads<'a>> Reads<'a> for Tap<'a,'_,R> where R::Row:Eq {
 type Row=R::Row;
 type Error=R::Error;
 fn key(&self,c:u16,k:&[Value<'a>])->Result<Held<Option<R::Row>>,R::Error>{
    let answer=self.0.key(c,k);
    self.1.borrow_mut().push((c,k.to_vec(),answer.as_ref().ok().copied(),vec![]));
    answer
 }
 fn field(&self,row:R::Row,f:u32)->Option<Value<'a>>{
    let value=self.0.field(row,f);
    let mut entries=self.1.borrow_mut();
    let entry=entries.iter_mut().find(|e|e.2==Some(Held::Yes(Some(row)))).unwrap();
    entry.3.push((f,value));
    value
 }
}
trait Handle {fn word(self)->u64;}
macro_rules! handles {($($t:ty),*)=>{$(impl Handle for $t{fn word(self)->u64{self as u64}})*}}
handles!(i64,u64,u32,usize);
impl Handle for (){fn word(self)->u64{0}}
fn value(data:&mut Vec<u8>,v:Value)->[u64;2]{
    match v{
        Value::Int(i)=>[2,i as u64],
        Value::Bool(b)=>[3,b as u64],
        Value::Text(s)=>{let p=data.len();data.extend(s.as_bytes());[1,(p as u64)|((s.len() as u64)<<32)]}
    }
}
fn found<T:Handle>(v:Option<Held<Option<T>>>)->[u64;2]{
    match v{None=>[3,999],Some(Held::NotHeld)=>[0,0],Some(Held::Yes(None))=>[1,0],Some(Held::Yes(Some(r)))=>[2,r.word()]}
}
fn read<'a>(data:&'a[u8],pair:&[u64])->Value<'a>{
    let bits=pair[1];
    match pair[0]{1=>{let p=bits as u32 as usize;Value::Text(std::str::from_utf8(&data[p..p+(bits>>32) as usize]).unwrap())},2=>Value::Int(bits as i64),3=>Value::Bool(bits==1),_=>panic!()}
}
fn packed(w:&[u64])->String{literal(&w.iter().flat_map(|n|n.to_le_bytes()).collect::<Vec<_>>())}
fn verdict(v:Option<Verdict>)->[u64;3]{
    match v{
        Some(Verdict::Changed)=>[0,0,0],Some(Verdict::Unchanged)=>[1,0,0],Some(Verdict::Refused(c))=>[2,c as u64,0],
        Some(Verdict::NotHeld)=>[3,0,0],Some(Verdict::Arguments)=>[4,0,0],
        Some(Verdict::Stored{slot,field})=>[5,slot as u64,field as u64],Some(Verdict::Fault)=>[6,0,0],None=>[7,0,0]
    }
}
#[derive(Default)]
struct Mode<'a>{
    mode:u64,nonce:Option<u64>,policy:Option<&'a DelegationPolicy<'a>>,expected:Option<CommitReceipt>,dry:Option<DryRun>,denied:Option<DelegationDenial>
}
fn check<'a,R:Reads<'a>>(form:&Form<'a>,arguments:&[Value<'a>],tap:&Tap<'a,'_,R>,ev:&Evaluation<'a,R::Row>,m:Mode)
where R::Row:Eq+Handle{
    let mut data=form.bytes().to_vec();
    let size=data.len() as u32;
    let args:Vec<_>=arguments.iter().flat_map(|&v|value(&mut data,v)).collect();
    let mut rows=vec![];
    let entries=tap.1.borrow();
    let mut calls=0;
    let mut failure=false;
    for (c,k,f,fields) in entries.iter(){
        rows.extend([*c as u64,k.len() as u64]);
        rows.extend(found(*f));
        failure|=f.is_none();
        rows.push(fields.iter().filter(|x|x.1.is_some()).count() as u64);
        for &v in k {rows.extend(value(&mut data,v));}
        calls+=fields.len();
        for &(field,v) in fields{if let Some(v)=v{rows.push(field as u64);rows.extend(value(&mut data,v));}}
    }
    let mut policy=vec![m.mode,m.nonce.is_some() as u64,m.nonce.unwrap_or(0),2,8,64,0];
    if let Some(p)=m.policy{
        policy[3]=match p.ceiling{EffectCeiling::ReadOnlyOnly=>0,EffectCeiling::RequireReceiptForWrites=>1,EffectCeiling::AllowBoundedWrites=>2};
        policy[4]=p.max_changed_rows as u64;
        policy[5]=p.max_changed_fields as u64;
        if let Some(list)=p.allowed_collections{policy[6]=1;policy.extend(list.iter().map(|&x|x as u64));}
    }
    let approval=m.expected.as_ref().map_or(&[][..],|x|&x.0[..]);
    let mut dst=[0xaaaa_u64;452];
    let mut digest=[0xaa;32];
    let status=ffi::op_execute(&data,size,&args,&rows,&policy,approval,&mut dst,&mut digest).unwrap();
    assert_eq!(status,if failure{21}else{0});
    assert_eq!(&dst[..3],&verdict(ev.verdict()),"{data:?} {rows:?}");
    assert_eq!(dst[7],entries.len() as u64);
    assert_eq!(dst[8],calls as u64);
    assert_eq!(dst[9],if failure{999}else{0});
    assert_eq!(dst[3],ev.reads().count() as u64);
    for (i,r) in ev.reads().enumerate(){
        let p=32+12*i;
        assert_eq!(dst[p],r.collection as u64);
        assert_eq!(dst[p+1],r.key.len() as u64);
        assert_eq!(&dst[p+2..p+4],&found(Some(r.found)));
        for (j,&v) in r.key.iter().enumerate(){assert_eq!(read(&data,&dst[p+4+2*j..]),v);}
    }
    assert_eq!(dst[4],ev.changes().count() as u64);
    let mut total=0;
    for (g,change) in ev.changes().enumerate(){
        let p=32+12*dst[128+g] as usize;
        assert_eq!(dst[p],change.collection as u64);
        assert_eq!(dst[p+3],change.row.word());
        assert_eq!(dst[p+1],change.key.len() as u64);
        for (j,&v) in change.key.iter().enumerate(){assert_eq!(read(&data,&dst[p+4+2*j..]),v);}
        let mut it=change.fields();
        for i in 0..dst[5] as usize{
            let x=136+4*i;
            if dst[x]==g as u64{
                assert_eq!(it.next(),Some((dst[x+1] as u32,read(&data,&dst[x+2..]))));
                total+=1;
            }
        }
        assert_eq!(it.next(),None);
    }
    assert_eq!(dst[5],total);
    if let Some(d)=m.dry{
        assert_eq!(digest,d.receipt.0);
        assert_eq!(dst[14],(d.effect==EffectClass::Mutating) as u64);
        assert_eq!(&dst[12..14],&[d.changed_rows as u64,d.changed_fields as u64]);
        assert_eq!(ev.verdict(),Some(d.verdict));
    }else{assert_eq!(digest,[0;32]);}
    use DelegationDenial::*;
    let denial=match m.denied{
        None=>[0,0],Some(WriteNotPermitted)=>[1,0],Some(ReceiptRequired)=>[2,0],
        Some(ReceiptDrifted{actual_verdict,actual_changed_rows,actual_changed_fields})=>{
            assert_eq!(ev.verdict(),Some(actual_verdict));
            assert_eq!(&dst[12..14],&[actual_changed_rows as u64,actual_changed_fields as u64]);[3,0]},
        Some(CollectionNotAllowed{collection})=>[4,collection as u64],
        Some(RowBudgetExceeded{changed_rows,limit})=>{assert_eq!(dst[12],changed_rows as u64);[5,limit as u64]},
        Some(FieldBudgetExceeded{changed_fields,limit})=>{assert_eq!(dst[13],changed_fields as u64);[6,limit as u64]}
    };
    assert_eq!(&dst[10..12],&denial);
    RUNS.fetch_add(1,Ordering::Relaxed);
    record(||format!("if not op_fixture(data: b\"{}\", size: {size}, arguments: b\"{}\", snapshot: b\"{}\", rules: b\"{}\", approval: b\"{}\", want: b\"{}\", digest: b\"{}\", status: {status}): return false",literal(&data),packed(&args),packed(&rows),packed(&policy),literal(approval),packed(&dst[..15]),literal(&digest)),20);
}
pub fn evaluate<'a,R:Reads<'a>>(form:&Form<'a>,args:&[Value<'a>],r:&R,ev:&mut Evaluation<'a,R::Row>)->Result<Verdict,R::Error>
where R::Row:Eq+Handle{
    let old=crate::ALLOCATIONS.replace(None);
    let tap=Tap(r,RefCell::new(vec![]));
    let result=exact_operation::evaluate(form,args,&tap,ev);
    check(form,args,&tap,ev,Mode::default());
    crate::ALLOCATIONS.set(old);
    result
}
