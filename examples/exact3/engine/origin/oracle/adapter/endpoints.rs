// Separate supplemental binary. The unmodified suite has no direct calls
// to several public clock/selection methods or the unstored tally.
include!("fixtures/served_host.rs");
use exact_engine_origin::{ClockEntries, CollectionLinks, development_plan, reads_elapsed_clock, reads_wall_clock};

#[test]
fn origin_endpoints() {
    let dir=std::path::PathBuf::from(std::env::var_os("EO_OUT").unwrap());
    for (raw,expected) in [("https://a:\t/",Some("https://a/")),("https://a:\n/",Some("https://a/")),
            ("https://\t/example.com",Some("https://example.com/")),("https://a:/",None),("https:///example.com",None)] {
        assert_eq!(exact_core_fetch::normalized_request_url(raw).as_deref(),expected,"{raw:?}");
    }
    for length in [16_373,16_374,16_375,65_536] {
        let path="x".repeat(length);
        let url=exact_core_fetch::normalized_request_url(&format!("https://a/\t{path}")).unwrap();
        assert_eq!(url,format!("https://a/{path}"));
        println!("ORACLE normalized {length} {}",url.len());
    }
    for b in 0..=255 {
        let entries=ClockEntries::from_bits(b);
        assert_eq!(entries.bits(),b&7);
    }
    for name in ["notebook","projected","flat","mapped","paged"] {
        let bytes=std::fs::read(dir.join(name)).unwrap();
        let plan=development_plan(&bytes,Admission::Open).unwrap();
        let shape=exact_engine_origin::shape_id(&plan).unwrap();
        let descriptor=exact_engine_origin::descriptor(&plan,APP).unwrap();
        assert_eq!(shape,descriptor.collections[0].shape);
        let other=exact_engine_origin::catalog(&plan,APP,shape^1).unwrap();
        assert_eq!(shape^1,other.collections[0].shape);
        let clocks=ClockEntries::for_plan(&plan);
        let links=CollectionLinks::for_plan(plan.declaration());
        let wall=reads_wall_clock(&plan);
        let elapsed=reads_elapsed_clock(&plan);
        assert_eq!(clocks.wall,wall);
        assert_eq!(clocks.elapsed,elapsed||clocks.wake);
        println!("ORACLE {name} {} {wall} {elapsed} {}",clocks.bits(),links.has_projected_order());
    }
    let bytes=std::fs::read(dir.join("flat")).unwrap();
    let mut engine=Collecting::new(&bytes,7,Box::new(Fixed),DEFAULT_VIEWPORT,origin()).unwrap();
    engine.open("/").unwrap();
    present(&mut engine);
    let mut port=ServedPort::new(&CollectionPlan::decode_flat(&bytes,Admission::Open).unwrap(),APP);
    serve(&mut engine,&mut port);
    let work=engine.take_work().pop().unwrap();
    assert_eq!(engine.unstored_replies(),0);
    let reply=Reply::Response{status:200,headers:vec![],body:BODY.to_vec()};
    assert_eq!(engine.deliver(&work.capability,reply),Verdict::Accepted);
    assert_eq!(engine.unstored_replies(),1);
    serve(&mut engine,&mut port);
    assert_eq!(engine.unstored_replies(),0);
}

#[test]
fn origin_recovery() {
    use exact_collection_door::{CollectionReply,OriginRefusal,ReplaceRefusal};
    let dir=std::path::PathBuf::from(std::env::var_os("EO_OUT").unwrap());
    let bytes=std::fs::read(dir.join("flat")).unwrap();
    let mut engine=Collecting::new(&bytes,8,Box::new(Fixed),DEFAULT_VIEWPORT,origin()).unwrap();
    engine.open("/").unwrap();
    present(&mut engine);
    let mut port=ServedPort::new(&CollectionPlan::decode_flat(&bytes,Admission::Open).unwrap(),APP);
    serve(&mut engine,&mut port);
    let work=engine.take_work().pop().unwrap();
    let reply=Reply::Response{status:200,headers:vec![],body:BODY.to_vec()};
    assert_eq!(engine.deliver(&work.capability,reply),Verdict::Accepted);
    let write=engine.take_collection_work().pop().unwrap();
    let error=CollectionReply::Replaced(Err(ReplaceRefusal::Port(OriginRefusal::RecoveryRequired)));
    let verdict=engine.deliver_collection(&write.capability,error);
    println!("ORACLE recovery {verdict:?} {}",engine.unstored_replies());
}

#[test]
fn origin_limits() {
    use exact_engine_origin::{field_number,port_write};
    use exact_origin_state::{Field,Point};
    fn overflow<T>(f:impl FnOnce()->T+std::panic::UnwindSafe) {
        let error=std::panic::catch_unwind(f).err().expect("expected checked overflow");
        let text=error.downcast_ref::<&str>().copied().or_else(||error.downcast_ref::<String>().map(String::as_str));
        assert_eq!(text,Some("attempt to add with overflow"));
    }
    assert_eq!(field_number(u32::MAX-1),u32::MAX);
    let point=Point::Set{key:"k".into(),fields:vec![(u32::MAX,Field::Bool(true))]};
    overflow(||field_number(std::hint::black_box(u32::MAX)));
    overflow(||port_write(1,&point));
    println!("ORACLE both field overflows refused");
}

#[test]
fn origin_development_access() {
    let dir=std::path::PathBuf::from(std::env::var_os("EO_OUT").unwrap());
    let bytes=std::fs::read(dir.join("flat")).unwrap();
    let mut engine=Collecting::new(&bytes,19,Box::new(Fixed),DEFAULT_VIEWPORT,origin()).unwrap();
    engine.open("/").unwrap();
    let mut pulses=Vec::new();
    engine.take_haptics(|p|pulses.push(p));
    let located=engine.located(0,0).is_some();
    let traced=engine.style_traced(|_,node,property,table|Err(format!("{node} {property} {table:?}")),(7,"font",&[2,4]));
    assert_eq!(traced.err().as_deref(),Some("7 font [2, 4]"));
    println!("ORACLE development {pulses:?} {located} {}",engine.engine().session());
}

#[test]
fn origin_styled_selections() {
    use exact_engine_origin::PlainPlatform;
    use exact_core_plan::StyleColumn;
    let dir=std::path::PathBuf::from(std::env::var_os("EO_OUT").unwrap());
    let bytes=std::fs::read(dir.join("flat")).unwrap();
    let selection=||CollectionLinks::FLAT.select(CollectionPlan::decode_flat(&bytes,Admission::Open).unwrap()).unwrap();
    let platform=||Box::new(PlainPlatform(Box::new(Fixed)));
    let links=exact_core_link::dynamic(StyleColumn::Web);
    let explicit=Collecting::from_styled_selection(selection(),23,platform(),DEFAULT_VIEWPORT,links,origin()).unwrap();
    let dynamic=Collecting::from_styled_dynamic(selection(),24,platform(),DEFAULT_VIEWPORT,origin()).unwrap();
    let error=Collecting::from_styled_selected(&[],25,platform(),DEFAULT_VIEWPORT,links,CollectionLinks::FLAT,origin()).err().unwrap();
    println!("ORACLE styled {} {} {error:?}",explicit.engine().session(),dynamic.engine().session());
}

#[cfg(all(exact_native,exact_canvas_images))]
#[test]
fn origin_native() {
    let dir=std::path::PathBuf::from(std::env::var_os("EO_OUT").unwrap());
    let bytes=std::fs::read(dir.join("flat")).unwrap();
    let mut engine=Collecting::new(&bytes,27,Box::new(Fixed),DEFAULT_VIEWPORT,origin()).unwrap();
    engine.open("/").unwrap();
    engine.set_presented_dialogs(&[]);
    let decision=engine.native_decision();
    let ack=engine.acknowledge_dialogs(Acknowledgement::new(27,0,0)).map(|v|v.len());
    let images=engine.image_sizes(&[]);
    println!("ORACLE native {} {} {} {} {ack:?} {images:?}",
             decision.request,decision.node,decision.generation,decision.allowed);
}

#[cfg(all(exact_native,exact_canvas_images))]
#[test]
fn origin_native_image() {
    let fixture=include_str!("../../../session/tests/fixtures/served-products/app.contract");
    let source=fixture.replacen("    column:\n", "    column:\n      image \"assets/item.png\" width=24\n",1);
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("app.contract");
    std::fs::write(&path,source).unwrap();
    let compiled=contract::compile_path_collection_mapped(&path).unwrap();
    let mut engine=Collecting::new(&compiled.envelope,29,Box::new(Fixed),DEFAULT_VIEWPORT,origin()).unwrap();
    engine.open("/").unwrap();
    let mut revision=0;
    while let Some(view)=engine.take_revision().unwrap() {
        let h=view.header;
        revision=h.revision;
        assert_eq!(engine.acknowledge(Acknowledgement::new(h.session,h.revision,h.generation)),Verdict::Accepted);
    }
    let rows=engine.engine().image_and_vector_rows().unwrap().0;
    assert_eq!(rows.len(),1);
    let sizes=rows.into_iter().map(|row|exact_image_api::ImageSize{
        session:29,revision,node:row.node,generation:engine.engine().node_generation(row.node).unwrap(),
        source:row.source,width:40.,height:20.,
    }).collect::<Vec<_>>();
    let accepted=engine.image_sizes(&sizes);
    assert_eq!(accepted,Verdict::Accepted);
    let repeated=engine.image_sizes(&sizes);
    assert_eq!(repeated,Verdict::Idle);
    println!("ORACLE native_image {accepted:?} {repeated:?}");
}

// Compile the stock two-key example. Compare the exposed values, including
// both keys, both projections, and every field, with the observer build.
#[test]
fn origin_catalog_words() {
    let source=include_str!("served_forms.rs").split_once("let composite = r#\"").unwrap().1
        .split_once("\"#;").unwrap().0;
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("app.contract");
    std::fs::write(&path,source).unwrap();
    let plan=contract::compile_path_collection_mapped(&path).unwrap().plan;
    let shape=exact_engine_origin::shape_id(&plan).unwrap();
    let descriptor=exact_engine_origin::descriptor(&plan,APP).unwrap();
    let other=exact_engine_origin::catalog(&plan,APP,shape^1).unwrap();
    assert_eq!(shape,descriptor.collections[0].shape,"shape did not follow the schema loan");
    let mut words=vec![shape];
    for d in [descriptor,other] {
        let c=&d.collections[0];
        words.extend([c.id,c.shape,c.version,c.fields.len() as u32,c.primary.len() as u32]);
        words.extend(c.primary);
        words.push(c.order.len() as u32);
        for o in c.order { words.extend([o.field,o.descending as u32]); }
        for source in d.sources { words.push(source.id); words.extend(source.collections); }
        words.extend([c.prefix_len as u32,c.holding as u32]);
        for f in c.fields { words.extend([f.number,f.scalar as u32,f.nullable as u32]); }
    }
    let output=format!("ORACLE catalog {words:?}");
    println!("{output}");
    if let Some(file)=std::env::var_os("EO_EXPECT_CATALOG") {
        assert_eq!(output,std::fs::read_to_string(file).unwrap(),"catalog payload mismatch");
    }
}
