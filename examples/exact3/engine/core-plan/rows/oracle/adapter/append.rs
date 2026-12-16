use super::*;
use rows::abi;
use exact_core_data::projection;
use exact_core_regions::template::{Kept, Occurrences};

fn projections(p:&Plan,first:usize,len:usize)->Vec<u32>{
    let (rows,code,pages,resources,types,fields)=cd_projection(p);
    let mut flat=vec![0;2*len];
    assert!(abi::cp_rows_projections(&rows,&code,&pages,&resources,&types,&fields,first.try_into().unwrap(),&mut flat).unwrap());
    flat
}
pub(super) fn alias(p: &Plan, index: usize) -> Option<SlotsId> {
    p.derives.get(index)?;
    let view=projections(p,index,1);
    abi::cp_rows_alias(u32::try_from(p.slots.len()).unwrap(),view[0],view[0]!=u32::MAX)
        .unwrap().checked_sub(1).map(|id|SlotsId(u32::try_from(id).unwrap()))
}

pub(super) fn lengths(p:&Plan,bytes:&[u8],steps:&mut [Step],deriving:u32){
    let pages:Vec<_>=p.resource_pages.iter().map(|r|r.resource.0).collect();
    let flats=if pages.is_empty(){vec![]}else{projections(p,0,p.derives.len())};
    let mut changes=vec![0; if pages.is_empty(){0}else{steps.len()*3}];
    let n=abi::cp_rows_lengths(bytes,u32::try_from(p.slots.len()).unwrap(),deriving,u32::try_from(steps.len()).unwrap(),&pages,&flats,&mut changes).unwrap();
    for row in changes[..n as usize*3].chunks_exact(3){
        steps[row[0] as usize].projected_length(SlotsId(row[1]),row[2]);
    }
}

pub(super) fn committed<'a>(p:&Plan,state:&'a State,id:DerivesId)->Option<&'a Value>{
    let d=state.derives.get(id.0 as usize)?.as_ref()?;
    let resource=abi::cp_rows_committed(u32::try_from(p.slots.len()).unwrap(),d.slot.0,d.alias.is_some()).unwrap().checked_sub(1)? as usize;
    let book=state.data.as_deref()?;
    book.page_projections(resource)?.committed(id.0 as usize,book.aggregate(resource,None)?)
}
pub(super) type Link=fn(&rows::Program<'_>,&Plan,u32,&mut dyn Scope,&dyn Kept)->Result<Option<Occurrences>,Trap>;

pub(super) fn appended(program:&rows::Program<'_>,p:&Plan,region:u32,scope:&mut dyn Scope,kept:&dyn Kept)->Result<Option<Occurrences>,Trap>{
    let mut total=[0];
    let mut reply=0;
    let mut len=None;
    let mut landing=None;
    let mut result:Option<Occurrences>=None;
    let mut prefix=0;
    let mut code=&[][..];
    let mut suffix=false;
    loop {
        let sizes:Vec<_>=result.iter().flat_map(|found|found.keyed.iter().map(|(_,key)|key.bytes as u64)).collect();
        let request=abi::cp_rows_landing(reply,program.member_questions.is_some(),landing.is_some(),suffix,
            len.is_some(),result.is_some(),code,prefix as u64,&sizes,&mut total).unwrap();
        match request {
            0=>return Ok(None),
            1=>{
                let (book,questions)=program.member_questions.unwrap();
                len=kept.unique_len(true);
                landing=projection::landing(book,p,region,questions,len);
                if let Some(view)=&landing{
                    code=p.code(p.regions[region as usize].key);
                    suffix=view.append.is_some();
                }
            },
            2=>{
                let (tail,bytes)=landing.as_ref().unwrap().append.as_ref().unwrap();
                prefix=*bytes;
                let forest=crate::tabs::forest(crate::lists::cells::authored(program.program))?;
                result=forest.appended(region,p,scope,kept,len.unwrap(),*bytes,tail)?;
            },
            3=>result=Some((program.links.occurrences)(program.program,p,region,scope,&exact_core_regions::template::Fresh)?),
            4|5=>{
                let page=landing.unwrap();
                if request==4 {
                    if let Some(reads)=scope.reads(){reads.insert(page.cell);}
                }
                page.keys.record(region,total[0] as usize);
                return Ok(result)
            },
            _=>unreachable!(),
        }
        reply=request;
    }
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
