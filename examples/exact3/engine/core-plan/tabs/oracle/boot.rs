#[test]
fn boot_tablist() {
    for count in include!("counts.rs") {
        for reversed in [false, true] {
            let mut v=vec![Entry::default(),Entry::default()];
            v[0].kids=vec![1];
            v[0].strings[KEY]=Some("home".into());
            v[0].strings[BACK]=Some("back".into());
            v[1].parent=Some(0);
            v[1].strings[ROLE]=Some("tablist".into());
            for t in include!("order.rs") {
                let i=v.len();
                let mut tab=Entry::default();
                tab.strings[ROLE]=Some("tab".into());
                tab.strings[CONTROLS]=Some(format!("panel-t{t}"));
                tab.selected=!reversed && t==0;
                tab.parent=Some(1);
                tab.direct=true;
                v[1].kids.push(i);
                v.push(tab);
            }
            for t in 0..count {
                let i=v.len();
                let mut panel=Entry::default();
                panel.strings[ROLE]=Some("tabpanel".into());
                panel.strings[ID]=Some(format!("panel-t{t}"));
                panel.waiting=Some(format!("/0:4:s:t{t}/0"));
                panel.parent=Some(0);
                v[0].kids.push(i);
                v.push(panel);
            }
            let mut tree=Tree(v);
            loop {
                let opened=tree.to_open();
                if opened.is_empty() { break; }
                for site in opened {
                    let i=tree.0.iter().position(|e|e.waiting.as_ref()==Some(&site)).unwrap();
                    tree.0[i].waiting=None;
                    if tree.0[i].str(ID)==Some("panel-t0") {
                        let mut route=Entry::default();
                        route.parent=Some(i);
                        route.direct=true;
                        route.strings[KEY]=Some("home".into());
                        let j=tree.0.len();
                        tree.0[i].kids.push(j);
                        tree.0.push(route);
                    }
                }
            }
        }
    }
}
