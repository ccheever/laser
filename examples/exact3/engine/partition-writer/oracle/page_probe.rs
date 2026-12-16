
#[cfg(test)]
pub(crate) fn check_consumer<D: StoreDirectory>(writer: PagedWriter<'_, D>) {
    use exact_collection_door::{CollectionOp, CollectionReply};
    let mut service = PW_CONSTRUCTOR;
    let op = CollectionOp::Open { app_id: "dev.exact.pages".into(), name: "feed".into() };
    assert!(service.post(Posted::Origin(CollectionWork { capability: 8u32, op })).is_none());
    assert_eq!(service.unanswered(), 1);
    assert!(matches!(service.step(), Served::Answered(Answer::Origin {
        capability: 8, reply: CollectionReply::Opened(Ok(_)),
    })));
    assert_eq!(service.unanswered(), 0);
    assert!(matches!(service.step(), Served::Idle | Served::Owed));
}
