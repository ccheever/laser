
#[test]
fn pw_public_consumers() {
    use crate::served_outcome_tests::{open_as, run, writer};
    let (dir, (_root, path)) = (tests::Dir::default(), tests::directory());
    let mut w = writer(&dir, &path, tests::Seed::None);
    assert!(!w.fenced());
    let open = open_as("items");
    assert_eq!(SlotKind::collection(&open), Ok(SlotKind::Open));
    served_settles_tests::post(&mut w, 1, open);
    assert_eq!(w.unanswered(), 1);
    let answers = served_settles_tests::drain(&mut w, 4);
    assert!(matches!(answers.as_slice(), [(1, CollectionReply::Opened(Ok(_)))]));
    assert!(matches!(run(&mut w, CollectionOp::Replace { rows: vec![] }),
                     CollectionReply::Replaced(Ok(_))));
    assert_eq!(w.unanswered(), 0);
    assert!(served::passing(&exact_collection_api::Refusal::Busy));
}

// Additional private witness, run separately after the unmodified suites.
#[test]
fn pw_page_consumer() {
    use crate::tests::{directory, Dir, Lite};
    use exact_collection_api::{Collection, Field, Holding, Projection, Scalar, Source};
    use exact_collection_door::collection_id;
    use paged::{PageCommit, PagedWriter};
    let (_temp, path) = directory();
    let app_id = "dev.exact.pages";
    let name = "feed";
    let id = collection_id(app_id, name).unwrap();
    let schema = Descriptor {
        sources: &[Source { id: 3, collections: &[id] }],
        collections: &[Collection {
            id, shape: 1, version: 1, holding: Holding::Windowed,
            fields: &[Field { number: 1, scalar: Scalar::Unsigned, nullable: false, apart: None }],
            primary: &[1],
            order: &[Projection { field: 1, descending: false }],
            prefix_len: 0,
        }],
    };
    let part = Partition { schema: &schema, app_id, name, origin_links: None };
    let mut w = PagedWriter::launch(Dir::<Lite>::default(), &path, part, exact_store_api::MAX_BATCH_BYTES).unwrap();
    assert!(w.read(1).is_ok());
    let first = PageCommit {
        load_id: None, page: 1, final_page: true, next_token: None,
        rows: vec![exact_collection_api::Row {
            shape: 1, version: 1, fields: vec![exact_collection_api::Value::Unsigned(9)],
        }],
    };
    let ack = w.post_page(first.clone()).unwrap();
    assert_eq!(w.post_page(first).unwrap(), ack);
    paged::check_consumer(w);
}
