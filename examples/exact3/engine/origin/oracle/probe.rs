use super::*;
use std::io::Write as IoWrite;

pub(super) fn emit(line: String) {
    let mut file=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("EO_TRACE").unwrap()).unwrap();
    file.write_all(format!("{line}\n").as_bytes()).unwrap();
}
pub(super) fn hex(s:&[u8])->String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn observe(plan:&CollectionPlan, app:&str) {
    let clocks=ClockEntries::for_plan(plan);
    let ops=wire::instructions(plan);
    let mut resources=Vec::new();
    for r in &plan.plan().resources {
        let source=plan.plan().str(r.source).as_bytes();
        resources.extend((u32::try_from(source.len()).unwrap()).to_le_bytes());
        resources.extend(source);
    }
    emit(format!("clocks {} {} {} {} x{} x{}",clocks.wake,clocks.wall,reads_elapsed_clock(plan),clocks.bits(),hex(&ops),hex(&resources)));
    let Ok(schema)=wire::schema(plan) else {return};
    let Ok(d)=descriptor(plan,app) else {return};
    let c=&d.collections[0];
    let mut v=vec![c.id,c.shape,c.version,u32::try_from(c.fields.len()).unwrap(),
        u32::try_from(c.primary.len()).unwrap(),c.primary[0],c.primary.get(1).copied().unwrap_or(0),
        u32::try_from(c.order.len()).unwrap(),c.order[0].field,u32::from(c.order[0].descending),
        c.order.get(1).map_or(0,|x|x.field),d.sources.first().map_or(0,|s|s.id),
        u32::try_from(c.prefix_len).unwrap(), c.holding as u32];
    for f in c.fields {v.extend([f.number,f.scalar as u32,u32::from(f.nullable)])}
    emit(format!("catalog {} {} {}",hex(&schema),hex(app.as_bytes()),hex(&v.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>())));
}

#[cfg(test)]
#[test]
fn eo_additional_declarations() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let notebook=contract::compile_path_collection_mapped(&root.join("apps/notebook/app.contract")).unwrap();
    observe(&notebook.plan,"dev.example.notebook");
    for links in [CollectionLinks::NOTEBOOK,CollectionLinks::FLAT.with_projected_order()] {
        let _=links.check(&notebook.plan);
    }
    let source=r#"type Note = {
  id: string,
  mood: enum<"calm","loud">,
  owner: Id<Person>,
  rank: Id<Person, number>,
}
collection notes: Note key id origin:
  order (id)
component Notes:
  action drop:
    write notes.remove("k")
  view:
    column:
      button "drop" press=drop
      list virtualized=true height=384 estimated-item-height=48:
        for n in notes:
          row height=48:
            text n.id
"#;
    let (_dir, app)=crate::development_tests::compiled_from(source);
    observe(&app.plan,"dev.example.例");
    for n in [i64::MIN,-9007199254740992,-9007199254740991,0,9007199254740991,9007199254740992,i64::MAX] {
        let v=records::Value::Signed(n);
        let presented=records::Presented {
            at: records::Located {
                identity:records::Identity { collection:1,key:vec![v.clone()] },
                position:records::Position { key:vec![v.clone()],order:vec![v.clone()] },
            },
            row:records::Row { shape:1,version:1,fields:vec![v] },
        };
        emit(format!("inexact {n} {}",served::inexact(&presented)));
    }
}

#[cfg(test)]
#[test]
fn eo_fixture_inputs() {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let trace=std::path::PathBuf::from(std::env::var_os("EO_TRACE").unwrap());
    let out=trace.parent().unwrap();
    for (name,path) in [
        ("notebook","apple/tool/tests/origin/default-order/app.contract"),
        ("projected","engine/origin/tests/fixtures/notebook_projected.contract"),
        ("flat","session/tests/fixtures/served-products/app.contract"),
        ("mapped","engine/origin/tests/fixtures/mapped_served.contract"),
        ("paged","engine/origin/tests/fixtures/paged_served.contract"),
    ] {
        let compiled=contract::compile_path_collection_mapped(&root.join(path)).unwrap();
        std::fs::write(out.join(name),compiled.envelope).unwrap();
    }
    std::fs::write(out.join("reply-body"),[b' ';200]).unwrap();
}
