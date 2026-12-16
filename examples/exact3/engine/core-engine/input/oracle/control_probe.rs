
#[cfg(all(test,exact_native))]
#[test]
fn ce_control_range_delivery() {
    use crate::failure_tests::{Host,Op};
    let plan=contract::compile(r#"component App
  state level = 0
  action setLevel(n: number)
    level = n
  view
    column
      input type="range" min=0 max=10 step=2 value=level input=setLevel aria-label="Level" testId="level"
      text level.toString() testId="output"
"#).unwrap();
    let mut host=Host::new(&plan);
    host.apply(&Op::Open("/"));
    host.apply(&Op::Present);
    for (text,want) in [("NaN",Verdict::CommitRefused),(" 5.3 ",Verdict::Accepted)]{
        let id=host.node("level");
        let target=exact_scene::Target::new(host.scene.header.revision,id,host.scene.item(id).unwrap().node.generation);
        let event=Event::Native{target,kind:exact_scene::NativeEvent::ControlInput,request:0,value:text.into()};
        assert_eq!(host.engine.post(event),Verdict::Queued);
        assert_eq!(host.engine.run(),want);
        host.apply(&Op::Present);
    }
    let id=host.node("output");
    assert_eq!(host.scene.row::<exact_scene::Text>(id).unwrap().1,"6");
}

// The probes below pass on the stock crate (stock_control) and on the adapter.
// Each holds a binding that no stock engine test observes (bindings.py):
// forcing its answer without calling K makes the probe fail.

// ce_input_field_flags and ce_input_is_literal: field policy bits on the scene item.
#[cfg(all(test,exact_native))]
#[test]
fn ce_field_policy_flags() {
    use crate::failure_tests::{Host,Op};
    use exact_scene::flag as f;
    let plan=contract::compile(r#"component App
  state name = "x"
  action edit(v: string)
    name = v
  action go
    name = "go"
  action seen
    name = "seen"
  view
    column
      input value="fixed" input=edit change=edit aria-label="Literal" testId="literal"
      input value=name focus=seen blur=seen submit=go aria-label="Computed" testId="computed"
"#).unwrap();
    let mut host=Host::new(&plan);
    host.engine.install_field_policy();
    host.engine.install_field_submit();
    host.apply(&Op::Open("/"));
    host.apply(&Op::Present);
    let mask=f::FIELDPOLICY|f::FIELDLITERAL|f::FIELDCOMPUTED|f::FIELDEDITABLE|f::FIELDREADONLY
        |f::FIELDFOCUS|f::FIELDBLUR|f::FIELDINPUT|f::FIELDCHANGE|f::FIELDKEY|f::FIELDSUBMIT;
    for (name,want) in [("literal",f::FIELDPOLICY|f::FIELDLITERAL|f::FIELDINPUT|f::FIELDCHANGE),
                        ("computed",f::FIELDPOLICY|f::FIELDCOMPUTED|f::FIELDFOCUS|f::FIELDBLUR|f::FIELDSUBMIT)] {
        let id=host.node(name);
        assert_eq!(host.scene.item(id).unwrap().node.flags&mask,want,"{name}");
    }
}

// holds refused: a Return on a refused revision is dropped, one on the shown revision runs.
#[cfg(all(test,exact_native))]
#[test]
fn ce_submit_follows_refused_revisions() {
    use crate::failure_tests::{Host,Op};
    use exact_engine_api::ShownInputs;
    let source="component App\n  state count = 0\n  action send\n    count = count + 1\n  view\n    column\n      input submit=send aria-label=\"Name\" testId=\"owner\"\n      button \"Go\" press=send testId=\"go\"\n      text count.toString() testId=\"count\"\n";
    let plan=contract::compile(source).unwrap();
    let mut h=Host::new(&plan);
    h.engine.install_field_submit();
    h.apply(&Op::Open("/"));
    h.apply(&Op::Present);
    let identity=h.engine.shown_identity();
    let node=h.node("owner");
    let generation=h.scene.item(node).unwrap().node.generation;
    assert!(h.apply(&Op::Press("go")).contains("Accepted"));
    let taken=h.apply(&Op::Take);
    let receipt=h.last.take().unwrap_or_else(|| panic!("{taken}"));
    assert_eq!(h.engine.refuse(receipt),Verdict::Accepted);
    h.apply(&Op::Present);
    let shown=h.scene.header.revision;
    let mut seen=Vec::new();
    for revision in [receipt.revision,shown] {
        let target=exact_scene::Target::new(revision,node,generation);
        let posted=h.engine.post_shown(identity,revision,generation,Event::Submit{target});
        seen.push(format!("{posted:?} {:?}",h.engine.run()));
        h.apply(&Op::Present);
    }
    let count=h.node("count");
    seen.push(h.scene.row::<exact_scene::Text>(count).unwrap().1.clone());
    assert_eq!(seen,["Queued Dropped","Queued Accepted","2"]);
}

// commands bind: host commands resolved with a revision travel with it and a refusal drops them.
#[cfg(all(test,exact_native))]
#[test]
fn ce_refused_revision_drops_its_host_commands() {
    use crate::failure_tests::{Host,Op,FIXTURE};
    let plan=contract::compile(FIXTURE).unwrap();
    let mut host=Host::new(&plan);
    host.apply(&Op::Open("/"));
    host.apply(&Op::Present);
    let mut seen=Vec::new();
    for (text,present) in [("c",false),("d",true)] {
        host.engine.window.pending_host_commands.push(crate::state::PendingHostCommand::Blur);
        host.apply(&Op::Type("edit",text.into()));
        assert!(host.apply(&Op::Take).starts_with("taken"));
        let ack=host.last.take().unwrap();
        let verdict=if present {host.engine.acknowledge(ack)} else {host.engine.refuse(ack)};
        let bound=host.engine.take_acknowledged_host_commands(ack);
        let later=host.engine.take_host_commands();
        seen.push(format!("{verdict:?} {bound:?} {later:?}"));
        host.apply(&Op::Present);
    }
    assert_eq!(seen,["Accepted [] []","Accepted [Blur] []"]);
}

// ce_input_render_reorder: the published reorder strings for lists, rows and handles.
#[cfg(all(test,exact_native))]
#[test]
fn ce_reorder_rows_carry_their_strings() {
    let src = r#"component App
  state left = ["a", "b", "c"]
  state right = ["d"]
  action onDrop(item: string, before: option<string>, ev: ReorderEvent)
    left = left
  view
    column
      list id="left" testId="left" virtualized=true reorderGroup="board" reorderdrop=onDrop estimated-item-height=40 height=200
        for row in left key=row
          column height=40
            box reorderFor="left" width=24 height=24
            text row
      list id="rightlist" testId="right" virtualized=true reorderGroup="g2" reorderdrop=onDrop estimated-item-height=40 height=200
        for row in right key=row
          column height=40
            box reorderFor="rightlist" width=24 height=24
            text row
"#;
    let plan=contract::compile(src).unwrap();
    let mut host=crate::failure_tests::Host::new(&plan);
    host.apply(&crate::failure_tests::Op::Open("/"));
    host.apply(&crate::failure_tests::Op::Present);
    let mut seen:Vec<_>=host.scene.rows::<exact_scene::Reorder>().values()
        .map(|(r,s)|format!("{} {} {s}",r.role,r.id_len)).collect();
    seen.sort();
    assert_eq!(seen,["0 4 leftboard","0 9 rightlistg2","1 0 a","1 0 b","1 0 c","1 0 d",
        "2 0 left","2 0 left","2 0 left","2 0 rightlist"]);
}
