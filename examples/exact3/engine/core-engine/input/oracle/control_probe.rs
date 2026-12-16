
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
