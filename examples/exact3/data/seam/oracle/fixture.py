from pathlib import Path
import os
def prepare(d):
    ref=Path(os.environ['RUST_TREE'])/'data/seam/tests/request_class.rs'
    source=ref.read_text().split('fn declared_fetch_request_handles_shared_dag_and_descending_record_fields() {')[1]
    start=source.split('    let dag_req =')[0]
    args=source[source.index('    let desc_arg ='):source.index('    let desc_req =')]
    (d/'dag.rs').write_text('pub fn dag(){\n'+start+args+'''
    match std::env::args().nth(1).as_deref() {
        Some("entries")=>{
            let declared=grants::declared(&plan);
            println!("declared {:?}",declared);
            println!("combined {:?}",grants::with_declared("secret.keep key",&plan));
            return
        },
        Some("absent-request") => {let _=declared_request(&plan,"missing",&[],|_|None);panic!("missing request accepted")},
        Some("absent-reply") => {let _=fetches::decode_source_reply(&plan,exact_plan::TypesId(0),"missing",Outcome::Response(Response{status:500,body:vec![],headers:vec![]}));panic!("missing reply accepted")},
        _ => {}
    }
    let mut names=Vec::new();
    let mut ends=Vec::new();
    for row in &plan.fetches {
        names.extend_from_slice(plan.str(plan.sources[row.source.0 as usize].name).as_bytes());
        ends.push(u32::try_from(names.len()).unwrap());
    }
    for name in ["dagFetch","postDesc","postAsc","missing",""] {
        let index=plan.fetch_named(name).map(|row|u32::try_from(plan.fetches.iter().position(|r|std::ptr::eq(r,row)).unwrap()).unwrap()).unwrap_or(u32::MAX);
        println!("seam_test_declared_row(names: {},ends: {},source: {})=={}",lit(&names),lit(ends.iter().flat_map(|i|i.to_le_bytes()).collect::<Vec<_>>()),lit(name),index);
    }
    body(&plan,"dagFetch",&[Value::Option(None),Value::Option(None)]);
    body(&plan,"postDesc",&[desc_arg]);
    body(&plan,"postAsc",&[asc_arg]);
}
''')
