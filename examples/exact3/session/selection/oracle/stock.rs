// Extra probes in state::tests, beside the unmodified acceptance cases.
#[test]
fn selection_oracle_state() {
    use crate::Provenance;
    use exact_session_host::selection::{Query, Target};
    use exact_studio::api::{Bounds, Op as B};
    use serde_json::json;
    let mut rows = vec![];
    let mut state = State::new(make().unwrap(), Box::new(make), None, String::new());
    for (opened, start, end, was, replacement) in [
        (&b"a\xc3\xa9x"[..],1,3,"é","Ωx"), (b"abc",0,3,"abc",""),
        (b"abc",2,2,"","!"), (b"abc",0,1,"b","x"),(b"abc",2,1,"","x"),
        (b"abc",0,4,"abc","x"), (b"\xc3\xa9",1,2,"",""),
        (b"\xf0\x90",0,3,"�","t"), (b"\xff\x80x",6,7,"x","?"),
        (b"\xf0\x80\x80\x80",0,0,"","a"),(b"",0,0,"","z"),
    ] {
        let place=api::EditPlace {file:"app.contract".into(),start,end,was:was.into()};
        state.between=vec![(0,Between::ResetPresentation),(0,Between::Call {
            op:Op::SetStyle{test_id:"b".into(),property:"opacity".into(),value:replacement.into()},
            source:Some(SourceEdit::Argument(place,replacement.into())),edit:None})];
        let before=state.source_at(opened,1);
        let after=state.source_at(opened,2);
        rows.push(json!(["replay",opened,start,end,was,replacement,before,after]));
    }
    state.between.clear();
    let no_host=state.studio(B::Read,None).unwrap_err();
    rows.push(json!(["missing",no_host,state.board_generation.get()]));
    let app=tempfile::tempdir().unwrap();
    let path=app.path().join("app.contract");
    let source=include_str!("selection_fixture.contract");
    std::fs::write(&path,source).unwrap();
    let make=move || exact_core_engine::CoreEngine::from_app(&path,1);
    let mut state=State::new(make().unwrap(),Box::new(make),Some(app.path()),String::new());
    state.handle(Op::Open("/".into())).unwrap();
    let scene=state.engine.selection_scene();
    let (table,_)=state.engine.development_locations().unwrap();
    let sites=table.node_locations().map(|(site,at)| (site,at.path.clone(),at.range)).collect::<Vec<_>>();
    for t in [Target::TestId("b".into()), Target::Node(0), Target::TestId("gone".into()), Target::Point([0.,0.])] {
        let picked=state.select(Query::Select(t.clone()));
        rows.push(json!(["scene",scene,sites,t,picked]));
    }
    state.board_config=Some((app.path().join("board"),Default::default()));
    for (op,bounds) in [(B::Read,Some(Bounds{live:3,refreshes:1})), (B::Read,Some(Bounds::DECLARED)),
                        (B::Select("missing".into()),None),(B::Read,None)] {
        let cursor=state.between.len();
        let outcome=match state.studio(op.clone(),bounds){
            Ok(Answer::Studio(Ok(exact_studio::api::Said::Board(b))))=>json!(["ok",b.bounds]),
            Ok(Answer::Studio(Err(e)))=>json!(["refused",e.code]),
            Err(e)=>json!(["error",e]), _=>panic!(),
        };
        rows.push(json!(["board",op,bounds,outcome,state.board_generation.get(),state.between.len()-cursor]));
    }
    let cursor=state.between.len();
    for n in [0,1,cursor] {
        let exists=state.replay_board(n).unwrap().is_some();
        rows.push(json!(["board_replay",n,exists,state.board_generation.get()]));
    }
    state.between.push((0,Between::Call{op:Op::Studio{op:B::Select("x".into()),bounds:None},edit:None,source:None}));
    let error=state.replay_board(cursor+1).err().unwrap();
    rows.push(json!(["board_failure",error,state.board_generation.get()]));
    let bytes=rows.iter().map(|r|r.to_string()+"\n").collect::<String>();
    std::fs::write(std::env::var("SES_STATE").unwrap(),bytes).unwrap();
}
