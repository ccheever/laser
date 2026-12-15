use crate::ffi;
pub(super) fn advance(
    saved: Option<Checkpoint>, input: &PageCommit, live: bool,
    #[cfg(test)] seed: AdmitSeed,
) -> Result<Advance, PageRefusal> {
    let c = saved.unwrap_or(Checkpoint::new(0,0,false,[0;32]));
    let mut x = [saved.is_some() as u64,c.id,c.page as u64,c.next as u64,
        input.load_id.is_some() as u64,input.load_id.unwrap_or(0),input.page as u64,
        input.final_page as u64,input.next_token.is_some() as u64,live as u64,0,0,0,0,0];
    #[cfg(test)]
    if seed==AdmitSeed::RetryByRows && saved.is_some() && input.load_id.is_none()
        && input.page==1 && c.page==1 && c.matches_rows(&input.rows)? {
        return Ok(Advance::Retry(c));
    }
    let mut rc=ffi::pw_advance(&mut x).unwrap();
    if rc==7 {
        x[10]=match c.matches_rows(&input.rows) {
            Ok(false)=>1, Ok(true)=>2, Err(Refusal::WrongShape)=>3,Err(e)=>return Err(e.into())
        };
        rc=ffi::pw_advance(&mut x).unwrap();
    }
    #[cfg(test)]
    if seed==AdmitSeed::RefuseStaged && rc==2 && c.next && c.id>1 && input.load_id==Some(c.id)
        && input.page<c.page && live {
        return Err(Refusal::StatePrecondition.into());
    }
    match rc {
        1=>Ok(Advance::Retry(c)),
        2=>Ok(Advance::Stage(Checkpoint::new(x[11],x[12] as u32,x[13]!=0,[0;32]))),
        3=>Err(Refusal::StatePrecondition.into()),
        4=>Err(PageRefusal::DifferentRows),
        5=>Err(Refusal::Exhausted.into()),
        6=>Err(Refusal::WrongPage.into()),
        8=>Err(Refusal::WrongShape.into()),
        _=>unreachable!(),
    }
}

pub(super) fn ack(saved:Checkpoint, seq:u64)->PageAck {
    let mut x=[0;15];
    x[11]=saved.id;
    x[12]=saved.page as u64;
    x[13]=saved.next as u64;
    ffi::pw_ack(&mut x,seq).unwrap();
    PageAck{head:super::head(x[14]),load_id:x[11],page:x[12] as u32,final_page:x[13]!=0}
}
