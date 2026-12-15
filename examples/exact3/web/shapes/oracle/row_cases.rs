#[test]
fn shapes_extra_tables() {
    let mut census = Census::default();
    let mut bake = Bake::default();
    for (id, value) in [(7, "[[1,\"--><script>\"]]"), (2, "[[42,\"μ\\n\"]]")] {
        bake.subjects.insert(id, value.into());
        census.row_tables.insert(id);
    }
    census.row_markup = Some(bake.into());
    assert!(!tables(&mut census).is_empty());
    assert!(tables(&mut census).is_empty());
}

#[test]
fn shapes_extra_live_property() {
    let app = tempfile::tempdir().unwrap();
    let src="type Block = { id: number, body: string, visible: bool }\ntype Document = { blocks: Block[] }\ncomponent Reader:\n  resource doc = document() as shape Document\n  view:\n    main:\n      column:\n        for block in doc.blocks key=block.id:\n          text block.body markup=\"markdown\" testId=block.body\n";
    let path = app.path().join("app.contract");
    std::fs::write(&path, src).unwrap();
    let (plan, map) = contract::compile_path_source_mapped(&path, src).unwrap();
    let mut replies = crate::live_replies::Replies::default();
    replies.live = true;
    let readers = Readers::inspect(&Plan::new(&plan), &map, app.path(), &mut replies).unwrap();
    assert!(readers.readers.values().any(|r| r.live_only));
}
