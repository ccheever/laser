#[test]
fn admission_route_probe() {
    macro_rules! compare {
        ($name:ident, $actual:expr, $expected:expr) => {{
            let actual=$actual;
            let expected=$expected;
            let name=stringify!($name);
            if std::env::var("ALTER_ADMISSION").as_deref()==Ok(name) {
                assert!(actual!=expected,"IGNORED {name}");
            } else {
                assert!(actual==expected,"MISMATCH {name}");
            }
            println!("CHECKED {name}");
        }}
    }
    let directory=tempfile::tempdir().unwrap();
    let app=directory.path();
    std::fs::write(app.join("app.json"),r#"{"app":{"id":"org.exact.test","name":"Test"}}"#).unwrap();
    let p=contract::compile("component App:\n  view:\n    input type=\"file\" aria-label=\"Photo\"\n").unwrap();
    compare!(admit_ios_plan,admit_ios_plan(&p,app,false),reference::admit_ios_plan(&p,app,false));
    compare!(check_ios_plan,check_ios_plan(&p,app,false,false),reference::check_ios_plan(&p,app,false,false));
    let mut row=reference::admit_ios_plan(&p,app,false).unwrap_err().remove(0);
    row.nodes=vec![NodesId(42)];
    row.binding=Some(exact_plan::BindingsId(u32::MAX));
    compare!(sites,row.sites(),reference::sites(&row));
    compare!(format_refusal_guidance,format_refusal_guidance("prop.navigationGrabber"),
             reference::format_refusal_guidance("prop.navigationGrabber"));
    compare!(product_refusals,product_refusals(&p,true,false),reference::product_refusals(&p,true,false));
    compare!(bar_menu_nodes,bar_menu_nodes(&p),reference::bar_menu_nodes(&p));
    let label=contract::compile("component App:\n  view:\n    text \"A\"\n").unwrap();
    compare!(ios_links,ios_links(&label,false,false,false,false),
             reference::ios_links(&label,false,false,false,false));
    println!("answers match");
}

#[test]
fn admission_boundary_probe() {
    let mut row=IosAdmissionRefusal{nodes:Vec::new(),binding:None,key:None,guidance:None,message:String::new()};
    for binding in [None,Some(0),Some(u32::MAX-1),Some(u32::MAX)] {
        row.binding=binding.map(exact_plan::BindingsId);
        row.nodes.clear();
        assert_eq!(row.sites(),reference::sites(&row));
        for i in 0..2048 {
            row.nodes.extend([NodesId(u32::MAX-i),NodesId(u32::MAX-i),NodesId(i)]);
        }
        assert_eq!(row.sites(),reference::sites(&row));
    }
    let image="image \"symbol:sf/star.fill\"";
    let accent="accent-color=\"light-dark(#aa2211, #ee8866)\"";
    let app=Path::new("tests/scene_admission");
    for (authored,old,new) in [
        (scene_text(&["accent","scheme"],0,false,"",false),image,format!("{image} color-scheme=transient")),
        (scene_text(&["accent"],0,false,"",true),accent,String::from("accent-color=\"Highlight\"")),
    ] {
        assert_eq!(authored.matches(old).count(),1);
        let p=contract::compile(&authored.replacen(old,&new,1)).unwrap();
        assert_eq!(admit_ios_plan(&p,app,false),reference::admit_ios_plan(&p,app,false));
    }
}
