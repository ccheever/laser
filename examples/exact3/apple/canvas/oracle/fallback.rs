// Poison only the K return after the real call. The observable answer
// must change. Replacing it with the independently executed Rust result
// must make this same assertion fail, even though Rust is correct.
fn fallback(name:&str, code:i32, swap:bool) {
    use exact_canvas::list::{Writer,Op};
    let mut w=Writer::new();
    w.op(Op::LineWidth,&[if name=="validate" || name=="preflight" {-1.} else {1.25}]);
    let bytes=w.finish();
    let lists=[bytes.clone()];
    let p=MeasureParagraph::default();
    use exact_schema::{AxisOffer,Paragraph,TextRun,TextStyle};
    let style=TextStyle::initial();
    let source=[TextRun{text:"a".into(),style,edges:Default::default(),inline:None}];
    let runs=[MeasureRun{text_count:1,..Default::default()}];
    let req=Measurement{runs:&source,paragraph:Paragraph::initial(style),width:AxisOffer::MinContent,height:AxisOffer::MaxContent,exclusions:&[],atoms:Default::default()};
    macro_rules! witness {
        ($call:expr,$reference:expr,$changed:expr) => {{
            let rust=$reference;
            FAULT.store(-code,Ordering::Relaxed);
            let actual=$call;
            assert_ne!(rust,$changed);
            assert_eq!(if swap {rust} else {actual},$changed,"bypassed {name}");
        }};
    }
    match name {
        "records"=>witness!(translated::records(&bytes).unwrap().len(),reference::records(&bytes).unwrap().len(),0),
        "lower"=>witness!(translated::lower(&lists).unwrap().len(),reference::lower(&lists).unwrap().len(),0),
        "preflight"=>witness!(translated::preflight(&lists),reference::lower(&lists).map(drop),Ok(())),
        "surfaces"=>{
            let canvas=exact_schema::NodeType::Canvas as u8;
            let nodes=[(canvas,"unknown")];
            let rust=stock_surface(&nodes,&[],false);
            witness!(admission::surfaces(&[canvas],canvas,&[],&[],false,|_|"unknown"),rust,None);
        }
        "validate"=>{
            let a=reference::records(&bytes).unwrap();
            let b=translated::records(&bytes).unwrap();
            witness!(translated::validate(&b[0]),reference::validate(&a[0]),Ok(()));
        }
        "advance"=>witness!(adapted::advance(metric,&[],&p,b"a").to_bits(),original::advance(metric,&[],&p,b"a").to_bits(),(-1f32).to_bits()),
        "width"=>witness!(adapted::width(&req,&runs,b"a",|_,_|1.).to_bits(),original::width(&req,&runs,b"a",|_,_|1.).to_bits(),0),
        _=>unreachable!(),
    }
}
