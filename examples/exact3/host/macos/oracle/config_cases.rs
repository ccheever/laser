include!("meta.rs");
fn config_cases() {
    let mut file=std::fs::File::create("config.tsv").unwrap();
    for i in 0u32..32 {
        let bit=|b:u32| i & (1u32<<b)!=0;
        let mut c=MacosAppConfig::defaults_for(if bit(0) {"mañana <&> \"'"} else {"App-test"});
        c.accessory=bit(0);
        c.window.keep_running=bit(1);
        c.explicit_otp_autofill=bit(2);
        c.window.width = if bit(1) {1060.125} else {2048.0};
        c.window.min_width = if bit(3) {0.00000012345} else {300.0};
        c.start_url="/?x=1&y=2".into();
        if bit(2) {c.url_schemes=vec!["app".into(),"mé<&".into()];}
        if bit(4) {c.workspace=Some(exact_macos::WorkspaceConfig{
            panes:vec!["left".into(),"右".into()],dividers:vec!["split".into()],
            rows:"scroll".into(),unsaved_indicator:bit(3).then(||"flag".into()),
            document_field:"edit".into(), document_title:"title".into()
        });}
        let xml=exact_macos::plist::render_info_plist_with_fonts(&c,bit(3)).unwrap();
        let fields=plist_fields(&c,"");
        let sizes=dimensions(&c);
        let schemes=pack(&c.url_schemes);
        let f=|b:&mut [u8]| k::mac_plist(&fields,&schemes,&sizes,bit(0),bit(2),bit(3),bit(1),b).unwrap();
        let mut out=vec![0;f(&mut []) as usize];
        assert_eq!(f(&mut out),xml.len() as u64);
        assert_eq!(std::str::from_utf8(&out).unwrap(),xml);
        writeln!(file,"plist\t{i}\t{}\t{}\t{}\t{}",hex(&fields),hex(&schemes),sizes.map(|x|x.to_string()).join(","),hex(xml.as_bytes())).unwrap();
    }
    for bits in [0u64, 1, 0x7fefffffffffffff,0x7ff0000000000000,0x7ff812345678efff,0x8000000000000000,0xfff0000000000000,(-1f64).to_bits(),10f64.to_bits(),11f64.to_bits()] {
        for index in 0..4 {
            let mut a=[10f64;4];
            a[index]=f64::from_bits(bits);
            let mut w=MacosAppConfig::defaults_for("app").window;
            [w.width,w.height,w.min_width,w.min_height]=a;
            let status=match w.validate(){
                Ok(())=>0,
                Err(e)=> ["width","height","minWidth","minHeight"].iter().position(|k|e.contains(&format!("window.{k} "))).map_or(5,|n|n+1)
            };
            let [a,b,c,d]=a.map(f64::to_bits);
            writeln!(file,"window\t{status}\t{a}\t{b}\t{c}\t{d}").unwrap();
        }
    }
    for name in ["","\u{2003}\t","\0","A","1","㍻"," - "] {
        for id in ["a","", "A.-_0", " ", "ë", "xx!", "x\0y"] {
            let mut c=MacosAppConfig::defaults_for(name);
            c.bundle_id=id.into();
            let status=match c.validate() { Ok(())=>0,Err(e) if e.starts_with("app name")=>1,_=>2 };
            writeln!(file,"identity\t{status}\t{}\t{}",hex(name.as_bytes()),hex(id.as_bytes())).unwrap();
        }
    }
    for store in [false,true]{
        for list in [vec![],vec![""],vec!["a"],vec!["a","b"],vec!["a","a"],vec!["x y"],vec!["\u{a0}"],vec!["\0"],vec!["\u{0085}"]]{
            let mut c=MacosAppConfig::defaults_for("a");
            c.store=store;
            c.store_sources=list.into_iter().map(String::from).collect();
            writeln!(file,"store\t{}\t{store}\t{}",c.validate().is_ok(),hex(&pack(&c.store_sources))).unwrap();
        }
    }
}

fn permission_cases(){
    let mut file=std::fs::File::create("permissions.tsv").unwrap();
    for i in 0u32..16 {
        let mut purposes=std::collections::BTreeMap::<String,String>::new();
        let mut callbacks=BTreeSet::<String>::new();
        if i&1!=0 {purposes.insert("NSCameraUsageDescription".into(),"Capture <&> 'x'".into());}
        if i&2!=0 {purposes.insert("NSMicrophoneUsageDescription".into(),"音声".into());}
        if i&4!=0 {callbacks.extend(["one".into(),"two&".into()]);}
        let (attr,tag,s)=if i&8!=0 {
            (r#"-exact-menu-keys="close-window=Control+Meta+&""#,1u8,"close-window=Control+Meta+&")
        } else {
            (r#"-exact-menu-remove="minimize""#,2u8,"minimize")
        };
        let plan=contract::compile(&format!("component App:\n  view:\n    column {attr}:\n      text \"Panel\"\n")).unwrap();
        let c=MacosAppConfig::defaults_for("Panel");
        let expected=plist::render_plan_permissions(&c,false,&plan,&purposes,&callbacks).unwrap();
        let plain=exact_macos::plist::render_info_plist(&c).unwrap();
        let (a,b)=plain.split_once("  <key>ExactStartURL</key>").unwrap();
        let fragment=expected.strip_prefix(a).unwrap().strip_suffix(b).unwrap().strip_suffix("  <key>ExactStartURL</key>").unwrap();
        let schemes=pack(&callbacks.into_iter().collect::<Vec<_>>());
        let pairs=pack(&purposes.iter().flat_map(|(n,v)|[n.clone(),v.clone()]).collect::<Vec<_>>());
        let usage=pack(&purposes.keys().cloned().collect::<Vec<_>>());
        let ent=plist::capture_entitlements(&purposes);
        let values=pack(&[s.to_string()]);
        writeln!(file,"{}\t{}\t{}\t{}\t{}\t{}\t{}",hex(&schemes),hex(&pairs),tag,hex(&values),
            hex(fragment.as_bytes()),hex(&usage),hex(ent.as_bytes())).unwrap();
    }
}
