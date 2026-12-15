// Each synchronous frame has a private one-slot table. Its generation
// cannot be reused by another live operation on the same table.
fn effect_reply(q: publication::WebRequest, status: u32, count: u32, bytes: u64,
                payload: u32) -> publication::WebCompletion {
    publication::WebCompletion { serial:q.serial, epoch:q.epoch, handle:q.handle,
        status,count,bytes,payload }
}

fn publication_start() -> (publication::WebPublicationEffects, Instant) {
    let mut state=publication::web_publication_effects(1).unwrap();
    assert_eq!(state.epoch,1);
    let q=publication::web_publication_request(&mut state,1,0).unwrap();
    assert_eq!((q.operation,q.capacity),(1,1));
    let start=Instant::now();
    let done=effect_reply(q,0,1,0,1);
    assert!(publication::web_publication_accept(&mut state,&done).unwrap());
    (state,start)
}

fn publication_end((mut state,start): (publication::WebPublicationEffects, Instant)) -> u64 {
    let handle=state.clock;
    let q=publication::web_publication_request(&mut state,2,handle).unwrap();
    assert_eq!((q.operation,q.handle),(2,1));
    let duration=start.elapsed();
    let done=effect_reply(q,0,duration.subsec_nanos(),duration.as_secs(),0);
    assert!(publication::web_publication_accept(&mut state,&done).unwrap());
    state.millis
}

pub(crate) fn publication_resolve(path: &Path) -> std::io::Result<PathBuf> {
    let mut state=publication::web_publication_effects(1).unwrap();
    assert_eq!(state.epoch,1);
    let q=publication::web_publication_request(&mut state,3,1).unwrap();
    assert_eq!((q.operation,q.handle,q.capacity),(3,1,1));
    let result=path.canonicalize();
    let done=match &result {
        Ok(_) => effect_reply(q,0,1,0,1),
        Err(_) => effect_reply(q,5,0,0,1),
    };
    assert!(publication::web_publication_accept(&mut state,&done).unwrap());
    match (state.resolved,state.problem,result) {
        (1,0,Ok(path)) => Ok(path),
        (0,1,Err(error)) => Err(error),
        _ => unreachable!("unmatched input completion"),
    }
}
