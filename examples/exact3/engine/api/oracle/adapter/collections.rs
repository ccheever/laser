
use exact_engine_api::ea_k;
use exact_collection_api as store;

pub fn collection_id(app_id:&str,name:&str)->Result<u32,store::Invalid>{
    let n=ea_k::ea_collection_id(app_id.as_bytes(),name.as_bytes()).unwrap();
    n.try_into().map_err(|_|store::Invalid::Length)
}

fn ea_kind(tag:u32, reply:bool)->CollectionKind {
    match ea_k::ea_collection_kind(tag,reply).unwrap() {
        0=>CollectionKind::Open,1=>CollectionKind::Edit,2=>CollectionKind::Read,
        3=>CollectionKind::Replace,4=>CollectionKind::Page,_=>unreachable!()
    }
}

fn ea_message(f:&mut std::fmt::Formatter<'_>, r:Option<&ReplaceRefusal>)->std::fmt::Result {
    let mut bytes=[0u8;160];
    let (k,code,actual,limit)=match r {
        None=>(0,0,0,0),
        Some(ReplaceRefusal::NotServed)=>(1,0,0,0),
        Some(ReplaceRefusal::NotOpened)=>(2,0,0,0),
        Some(ReplaceRefusal::Port(why))=>return ea_origin(f,why),
        Some(ReplaceRefusal::Store(why))=>{
            use store::Refusal::*;
            let mut size=(0,0);
            let code=match why {
                Gap(_)=>0,WrongSource=>1,WrongCollection=>2,WrongShape=>3,WrongKey=>4,WrongNumber=>5,
                WrongSpan=>6,WrongPage=>7,StaleTicket=>8,StatePrecondition=>9,OversizeBatch(s)=>{size=(s.actual,s.limit);10},
                Aborted=>11,Unposted=>12,LostAuthority=>13,Full=>14,Busy=>15,IncompatibleStore=>16,
                DamagedStore=>17,Exhausted=>18,LostReply=>19,HostFailure=>20,SchemaChanged=>21,
                OversizeDemand(_)=>22,LeaseExists=>23,GenerationExhausted=>26,TooManyTickets=>27,StrictRequired=>28
            };
            (4,code,size.0,size.1)
        }
    };
    let n=ea_k::ea_page_message(k,code,actual,limit,&mut bytes).unwrap();
    f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
}

fn ea_origin(f:&mut std::fmt::Formatter<'_>, why:&OriginRefusal)->std::fmt::Result {
    use OriginRefusal::*;
    let (tag,index,detail,app,name)=match why {
        SourceAssigned=>(0,0,0,"",""),IdCollision=>(1,0,0,"",""),InvalidCatalog=>(2,0,0,"",""),
        Descriptor=>(3,0,0,"",""),NotOpen=>(4,0,0,"",""),Damaged=>(5,0,0,"",""),
        RecoveryRequired=>(6,0,0,"",""),ProductLinks{name}=>(7,0,0,"",name.as_ref()),
        OtherApp{app,name}=>(8,0,0,app.as_ref(),name.as_ref()),
        EditSize(n)=>(9,*n,0,"",""),KeyPresent{index}=>(10,*index,0,"",""),
        KeyMissing{index}=>(11,*index,0,"",""),
        InvalidWrite{index,reason}=>(12,*index,*reason as u32,"",""),
        InvalidWindow(reason)=>(13,0,*reason as u32,"",""),
        Store(reason)=>(14,0,*reason as u32,"","")
    };
    let mut bytes=vec![0u8;(160+app.len()+name.len()).min(u32::MAX as usize)];
    loop {
        let n=ea_k::ea_origin_detail(tag,index as u64,detail,app.as_bytes(),name.as_bytes(),&mut bytes).unwrap();
        if n == -1 {
            let next=bytes.len().saturating_mul(2).min(u32::MAX as usize);
            if next==bytes.len(){return Err(std::fmt::Error)}
            bytes.resize(next,0);
            continue
        }
        return f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
    }
}
