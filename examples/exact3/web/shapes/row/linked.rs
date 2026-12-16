// An already-baked resource is a derive in the post-specialization plan.
// The four assigned row tests all stop at admission. This probe reaches
// Bake::prepare without needing the external Rust app-data executable.
#[test]
fn projected_baked_values() {
    let authored = r#"type Block = { id: number, body: string }
type Document = { blocks: Block[] }
component Reader:
  derive doc = Document(blocks=[Block(id=91, body="Hello **baked**"), Block(id=12, body="Hello **baked**")])
  view:
    main:
      column:
        for block in doc.blocks key=block.id:
          text block.body markup="markdown"
"#;
    let compiled = contract::compile(authored).unwrap();
    let plan = Plan::new(&compiled);
    let runner = plan.boot("/").unwrap();
    let name = plan
        .derives
        .iter()
        .find(|d| plan.str(d.name) == "doc")
        .unwrap()
        .name;
    let index = plan
        .regions
        .iter()
        .position(|r| r.kind == RegionKind::Each)
        .unwrap();
    let region = RegionsId(index as u32);
    let site = plan.nodes.iter().position(|n| n.arm.is_some()).unwrap();
    let mut readers = Readers::default();
    readers.readers.insert(
        site,
        Reader {
            live_only: false,
            region,
            key: vec![0],
            field: vec![1],
            resource: name,
            text: plan.region(region).subject,
        },
    );
    let rows = Bake::prepare(&plan, &runner, readers).unwrap();
    let children = parse("Hello **baked**").unwrap().data(site);
    assert_eq!(
        rows.subjects[&region.0],
        format!("[[91,{children}],[12,{children}]]")
    );
    assert!(rows.content(site, "Hello **baked**").unwrap().is_some());
    assert_eq!(rows.content.documents.len(),1);
    assert!(rows.content(site,"other document").is_err());
    assert!(rows.content.get(site+1,"Hello **baked**").is_none());
}
