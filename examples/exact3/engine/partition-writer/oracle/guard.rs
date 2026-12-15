
// Additional private witness, run separately after the unmodified suites.
#[test]
fn pw_guard_probe() {
    use crate::tests::{directory, Dir, Lite};
    use exact_collection_api::{Collection, Cut, Field, Holding, Projection, Scalar, Source};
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
    let mut answers = Vec::new();
    for op in [
        CollectionOp::Read { from: Cut::High, limit: usize::MAX },
        CollectionOp::Open { app_id: app_id.to_string(), name: name.to_string() },
        CollectionOp::Read { from: Cut::High, limit: usize::MAX },
        CollectionOp::Read { from: Cut::Low, limit: 257 },
        CollectionOp::CommitPage(Box::new(PageCommit {
            load_id: None, page: 2, final_page: true, rows: vec![], next_token: None,
        })),
        CollectionOp::Replace { rows: vec![] },
    ] {
        answers.push(w.answer(op));
    }
    assert!(matches!(answers[1], CollectionReply::Opened(Ok(_))));
    assert!(matches!(answers[3], CollectionReply::Read(Err(_))));
    assert!(matches!(answers[4], CollectionReply::Paged(ref reply) if reply.is_err()));
    let mut passing = Vec::new();
    for why in [exact_collection_api::Refusal::Busy,exact_collection_api::Refusal::Full] {
        passing.push(served::passing(&why));
    }
    std::fs::write(std::env::var_os("PW_GUARD").unwrap(),format!("{answers:?} {passing:?}")).unwrap();
}
