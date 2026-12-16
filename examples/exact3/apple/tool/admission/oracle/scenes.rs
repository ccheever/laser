// Feed the original compile-time fixtures through admission without
// touching a simulator. Mounted UIKit observations stay in scene_admission.
#[test]
fn scene_inputs(){
    let stable=std::path::Path::new("tests/scene_admission");
    let run=|source:&str| {
        let plan=contract::compile(source).unwrap();
        let _=super::admit_ios_plan(&plan,stable,false);
    };
    for name in ["app","head-order","alert-refusal","header-head","scoped-dialogs",
                 "two-tabs","safe_area","viewport_image_press","image-button"] {
        run(&std::fs::read_to_string(stable.join(format!("{name}.contract"))).unwrap());
    }
    let features=["head","region","accent","scheme","safe area"];
    for name in features {
        run(&scene_text(&[name],0,false,"",true));
    }
    run(&scene_text(&["accent","scheme"],0,false,"",false));
    for (routes,scroll) in [("routes nav\n  home \"/\"\n",false),("",true),
                            ("routes nav\n  home \"/\"\n  other \"/other\"\n",true)] {
        for retained in [8,64] {
            for cold in [false,true] {
                run(&scene_text(&features,retained,cold,routes,scroll));
            }
        }
    }
    let fixture=std::fs::read_to_string(stable.join("safe_area.contract")).unwrap();
    run(&fixture.replacen("viewport-fit=\"cover\"","viewport-fit=\"contain\"",1));
    run(&fixture.replacen("range(1)","range(15)",1));
    let routed=fixture.replacen("viewport-fit=\"cover\"","viewport-fit=(top(nav).name == \"covered\" ? \"cover\" : \"auto\")",1);
    run(&format!("routes nav\n  contained \"/\"\n  covered \"/covered\"\n{routed}"));
    run("component App\n  view\n    box width=40 height=20 background-color=\"red\"\n");
    run("component App\n  view\n    canvas accent-color=\"#123456\" color-scheme=\"dark\"\n");
    run(&border_text());
}
