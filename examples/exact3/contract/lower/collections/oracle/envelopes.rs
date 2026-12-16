use contract_lower::{lower_with_collection_port, LoweredPlan};
use exact_plan::{
    collection::{Declaration, Paging, WriteSite},
    SlotsId,
};
include!("adapter/loan.rs");

fn main() {
    let corpus = concat!(env!("CARGO_MANIFEST_DIR"), "/../corpus/");
    let read = |file: &str| std::fs::read_to_string(format!("{corpus}{file}.contract")).unwrap();
    let products = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/served_lowering.rs"
    ))
    .split("const PRODUCTS: &str = r#\"")
    .nth(1)
    .unwrap()
    .split("\"#;")
    .next()
    .unwrap();
    let paged = products.replace("collection items:", "  pointer \"/items\"\n  next from \"/nextCursor\" query \"cursor\"\n  max-pages 25\ncollection items:")
        .replace("  order (id)\n","  order served\n  title from \"/meta/title\"\n");
    let account = r#"type Entry = {
  id: string,
  title: string,
}
type Account = {
  state: string,
}
collection entries: Entry key id origin:
  order (title desc)
  partition account keep-sealed
component App:
  resource account = exactAccount() as shape Account
  action edit
    write entries.put(Entry(id="0", title="0"))
  view
    column
      button "Edit" press=edit
      list virtualized=true height=384 estimated-item-height=48
        for row in entries
          row height=48
            text row.title
"#;
    for (source, kind) in [
        (read("origin-collection-set"), 0),
        (paged, 1),
        (account.to_owned(), 2),
    ] {
        let file = contract_syntax::parse(&source).unwrap();
        let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let LoweredPlan::Collection(plan, bytes) =
            lower_with_collection_port(&checked, &analysis, None).unwrap()
        else {
            panic!()
        };
        let d = plan.declaration();
        let (meta, source, ends, writes) = collection_loan(d, kind, plan.paging(), &d.sites);
        let projected = plan.projected_order().map_or(u32::MAX, |p| p.0 .0);
        let descending = plan.projected_order().is_some_and(|p| p.1);
        let mut bad = d.clone();
        bad.pitch = 0.0;
        let refusal = exact_plan::collection::CollectionPlan::encode(plan.plan(), &[bad])
            .unwrap_err()
            .to_string();
        println!(
            "{}",
            serde_json::to_string(&(
                meta,
                source,
                ends,
                writes,
                plan.plan().encode(),
                bytes,
                projected,
                descending,
                refusal
            ))
            .unwrap()
        );
    }
}
