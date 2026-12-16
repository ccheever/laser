#[path="../canvas/commands.rs"] mod reference;
#[path="probe/commands.rs"] mod translated;
#[path="probe/admission.rs"] mod admission;

fn entry_checks() {
    use k_canvas::*;
    use exact_canvas::list::{Writer,Op};
    let mut w=Writer::new();
    w.op(Op::LineWidth,&[1.25]);
    let good=w.finish();
    let mut w=Writer::new();
    w.op(Op::LineWidth,&[-1.]);
    let bad=w.finish();
    for bytes in [&good,&bad] {
        let a=reference::records(bytes).unwrap();
        let b=translated::records(bytes).unwrap();
        assert_eq!(a.len(),b.len());
        assert_eq!(a[0].at(0),b[0].at(0));
        assert_eq!(reference::validate(&a[0]),translated::validate(&b[0]));
    }
    let refused=[good.clone(),bad];
    assert_eq!(translated::preflight(&refused),reference::lower(&refused).map(drop));
    let lists=[good.clone()];
    let lowered=translated::lower(&lists).unwrap();
    let stock=reference::lower(&lists).unwrap();
    assert_eq!(lowered.len(),stock.len());
    assert_eq!(lowered[0].a,stock[0].operands[0].to_bits());
    assert_eq!(apple_canvas_supported(0).unwrap(),reference::REPLAY[0] as u32);
    let mut view=[AppleCanvasView::default()];
    let loan=AppleCanvasLoan{lists:1,..Default::default()};
    assert_eq!(apple_canvas_publish(&[AppleRowInfo::default()],&[loan],&[good.len() as u32],
        &good,&mut view,&mut [AppleDrawCommand::default()],&mut []).unwrap(),stock.len() as i64);
    let mut names=[AppleSpan::default()];
    let mut text=[0;4];
    assert_eq!(apple_canvas_roster(br#"["tile"]"#,&mut names,&mut text).unwrap(),1);
    assert!(apple_canvas_registered(&names,&text,b"tile",false).unwrap());
    assert_eq!(admission::surfaces(b".C.C",b'C',&names,&text,false,|i|["","tile","","bad"][i]),Some("bad"));
    assert_eq!(apple_canvas_backing(65536,0,0,0).unwrap(),1);
    assert_eq!(apple_canvas_segment(b" abc",false,false,false,0).unwrap(),1);
    assert!(apple_canvas_wrap(0).unwrap());
    assert_eq!(apple_canvas_post(1).unwrap(),2);
    assert_eq!(apple_canvas_run_native(4).unwrap(),15);
    let mut wake=apple_canvas_wake_open(42).unwrap();
    assert_eq!(wake.handle,42);
    assert_eq!(apple_canvas_signal(&mut wake).unwrap(),700);
    assert_eq!(apple_canvas_release(&mut wake).unwrap(),0);
    assert_eq!(apple_canvas_release(&mut wake).unwrap(),701);
    assert!(apple_canvas_appearance(true,false).unwrap());
    assert_eq!(apple_canvas_test_node(b"id",7).unwrap(),7);
    assert_eq!(apple_canvas_apply_drawing(1,3).unwrap(),2);
    assert!(apple_canvas_waiting_on_mount(true,true).unwrap());
    assert_eq!(apple_canvas_image_sizes(1,false,true,true,0).unwrap(),2);
    assert!(apple_canvas_image_reply(5).unwrap());
    assert!(apple_canvas_shown_identity_same(1,2,1,2,true).unwrap());
    assert_eq!(apple_canvas_field_edit_queued(0,8).unwrap(),8);
    assert!(apple_canvas_drawing_only(false,true).unwrap());
    let p=MeasureParagraph::default();
    assert_eq!(adapted::advance(metric,&[],&p,b"ink"),original::advance(metric,&[],&p,b"ink"));
    use exact_schema::{AxisOffer,Paragraph,TextRun,TextStyle};
    let style=TextStyle::initial();
    let text="a\u{ad}b";
    let source=[TextRun{text:text.into(),style,edges:Default::default(),inline:None}];
    let runs=[MeasureRun{text_count:text.len() as u32,..Default::default()}];
    let req=Measurement{runs:&source,paragraph:Paragraph::initial(style),width:AxisOffer::MinContent,height:AxisOffer::MaxContent,exclusions:&[],atoms:Default::default()};
    let width=original::width(&req,&runs,text.as_bytes(),|_,_|1.);
    assert_eq!(adapted::width(&req,&runs,text.as_bytes(),|_,_|1.),width);
}
