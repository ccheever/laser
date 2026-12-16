use super::*;
use rows::abi;
use exact_core_data::projection;
use exact_core_regions::template::{Kept, Occurrences};

pub(super) fn alias(p: &Plan, index: usize) -> Option<SlotsId> {
    let view=exact_plan::bytecode::page_derive(p,index);
    abi::cp_rows_alias(p.slots.len() as u32,view.as_ref().map_or(0,|v| v.resource as u32),view.is_some())
        .unwrap().checked_sub(1).map(|id|SlotsId(id as u32))
}

pub(super) fn lengths(p:&Plan,bytes:&[u8],steps:&mut [Step],deriving:u32){
    let pages:Vec<_>=p.resource_pages.iter().map(|r|r.resource.0).collect();
    let mut flats=Vec::new();
    if !pages.is_empty(){
        for i in 0..p.derives.len(){
            let view=exact_plan::bytecode::page_derive(p,i);
            flats.extend(view.map_or([u32::MAX,0],|v|[v.resource as u32,v.field as u32]));
        }
    }
    let mut changes=vec![0; if pages.is_empty(){0}else{steps.len()*3}];
    let n=abi::cp_rows_lengths(bytes,p.slots.len() as u32,deriving,steps.len() as u32,&pages,&flats,&mut changes).unwrap();
    for row in changes[..n as usize*3].chunks_exact(3){
        steps[row[0] as usize].projected_length(SlotsId(row[1]),row[2]);
    }
}

pub(super) fn committed<'a>(p:&Plan,state:&'a State,id:DerivesId)->Option<&'a Value>{
    let d=state.derives.get(id.0 as usize)?.as_ref()?;
    let resource=abi::cp_rows_committed(p.slots.len() as u32,d.slot.0,d.alias.is_some()).unwrap().checked_sub(1)? as usize;
    let book=state.data.as_deref()?;
    book.page_projections(resource)?.committed(id.0 as usize,book.aggregate(resource,None)?)
}
pub(super) type Link=fn(&rows::Program<'_>,&Plan,u32,&mut dyn Scope,&dyn Kept)->Result<Option<Occurrences>,Trap>;

pub(super) fn appended(program:&rows::Program<'_>,p:&Plan,region:u32,scope:&mut dyn Scope,kept:&dyn Kept)->Result<Option<Occurrences>,Trap>{
    let Some((book, questions))=program.member_questions else {return Ok(None)};
    let len=kept.unique_len(true);
    let landing=projection::landing(book,p,region,questions,len);
    let code=p.code(p.regions[region as usize].key);
    let pick=|tried,found| abi::cp_rows_appended(true,landing.is_some(),landing.as_ref().is_some_and(|l|l.append.is_some()),len.is_some(),tried,found,code).unwrap();
    let mut action=pick(false,false);
    let mut suffix_result=None;
    let mut prefix=0;
    if action==1 {
        let (suffix,bytes)=landing.as_ref().unwrap().append.as_ref().unwrap();
        prefix=*bytes;
        let forest=crate::tabs::forest(crate::lists::cells::authored(program.program))?;
        suffix_result=forest.appended(region,p,scope,kept,len.unwrap(),*bytes,suffix)?;
        action=pick(true,suffix_result.is_some());
    }
    let found=match action {
        0=>return Ok(None),
        2=>(program.links.occurrences)(program.program,p,region,scope,&exact_core_regions::template::Fresh)?,
        3=>{
            if let Some(reads)=scope.reads(){reads.insert(landing.as_ref().unwrap().cell);}
            suffix_result.unwrap()
        }
        _=>unreachable!(),
    };
    let sizes:Vec<_>=found.keyed.iter().map(|(_,key)|key.bytes as u64).collect();
    let mut total=[0];
    assert_eq!(abi::cp_rows_key_charge(action==3,prefix as u64,&sizes,&mut total).unwrap(),0);
    landing.unwrap().keys.record(region,total[0] as usize);
    Ok(Some(found))
}
impl rows::Program<'_> {
    pub(super) fn occurrences(&self,p:&Plan,region:u32,scope:&mut dyn Scope,kept:&dyn Kept)->Result<Occurrences,Trap>{
        let mut result=None;
        if abi::cp_rows_occurrences(self.page_append.is_some(),false).unwrap()==1 {
            result=self.page_append.unwrap()(self,p,region,scope,kept)?;
        }
        if abi::cp_rows_occurrences(self.page_append.is_some(),result.is_some()).unwrap()==2 {
            return Ok(result.unwrap())
        }
        (self.links.occurrences)(self.program,p,region,scope,kept)
    }
}
