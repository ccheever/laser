// Compiled beside the original private functions in a scratch copy.
#[cfg(test)]
pub(super) fn observe(
    saved: Option<Checkpoint>, input: &PageCommit, live: bool, seed: AdmitSeed,
) -> Result<Advance, PageRefusal> {
    let result = advance(saved, input, live, seed);
    if seed != AdmitSeed::None { return result; }
    let prior = saved.unwrap_or(Checkpoint::new(0,0,false,[0;32]));
    let equal = match prior.matches_rows(&input.rows) {
        Ok(false) => 1, Ok(true) => 2, Err(_) => 3,
    };
    let (rc, value) = match &result {
        Ok(Advance::Retry(x)) => (1, Some(*x)),
        Ok(Advance::Stage(x)) => (2, Some(*x)),
        Err(PageRefusal::Store(Refusal::StatePrecondition)) => (3,None),
        Err(PageRefusal::DifferentRows) => (4,None),
        Err(PageRefusal::Store(Refusal::Exhausted)) => (5,None),
        Err(PageRefusal::Store(Refusal::WrongPage)) => (6,None),
        Err(PageRefusal::Store(Refusal::WrongShape)) => (8,None),
        _ => panic!("unexpected admission"),
    };
    let mut row = vec![saved.is_some() as u64,prior.id,prior.page as u64,prior.next as u64,
        input.load_id.is_some() as u64,input.load_id.unwrap_or(0),input.page as u64,
        input.final_page as u64,input.next_token.is_some() as u64,live as u64,equal,rc];
    let seq = prior.id.rotate_left(11);
    if let Some(v) = value {
        let a = ack(v,seq);
        assert!(a.head.last_op.is_none());
        row.extend([a.load_id,a.page as u64,a.final_page as u64,a.head.seq]);
    } else {row.extend([0;4]);}
    crate::record("load",&row);
    result
}

#[test]
fn boundaries() {
    use sha2::{Digest,Sha256};
    let mut n=0x9efd85u64;
    let mut draw=|| {n=n.wrapping_mul(6364136223846793005).wrapping_add(1); (n>>32) as usize};
    for _ in 0..1024 {
        let id=[1,2,u64::MAX][draw()%3];
        let page=[1,2,3,u32::MAX][draw()%4];
        let digest=if draw()%2==0 { Sha256::digest([]).into() } else { [0;32] };
        let prior=(draw()%8!=0).then_some(Checkpoint::new(id,page,draw()%2==0,digest));
        let input=PageCommit { load_id:[None,Some(id),Some(0)][draw()%3],
            page:[0,1,2,page,page.wrapping_add(1)][draw()%5],final_page:draw()%2==0,
            rows:vec![],next_token:(draw()%2==0).then(String::new)};
        let _=observe(prior,&input,draw()%2==0,AdmitSeed::None);
    }
}

#[test]
fn malformed_retry() {
    use exact_collection_api::{Row,Value};
    let prior=Some(Checkpoint::new(1,1,true,[0;32]));
    let input=PageCommit {load_id:Some(1),page:1,final_page:false,next_token:None,
        rows:vec![Row{shape:1,version:1,fields:vec![Value::Number(f64::NAN)]}]};
    let _=observe(prior,&input,true,AdmitSeed::None);
}
