// Every plan has exactly one Role binding and one Key handler. The
// unmodified names_role function supplies the answer for each catalogue.
// Read the immutable schema once, outside the bytecode comparison loop.
fn generated_access(mut p: exact_plan::Plan) -> (usize, [usize;4]) {
    let scene: serde_json::Value =
        serde_json::from_str(include_str!("../../../scene/tables/scene.json")).unwrap();
    let roles = |filter:Option<&str>| {
        let mut keys=Vec::new();
        for item in scene["roles"].as_array().unwrap() {
            if item["uikit"]["feature"]!="accessibility" ||
                !filter.is_none_or(|key| item["uikit"]["swift_flag"]==key) { continue; }
            keys.push(item["name"].as_str().unwrap().to_string());
            for a in item["aliases"].as_array().into_iter().flatten() {
                keys.push(a.as_str().unwrap().to_string());
            }
        }
        keys
    };
    let tables=[roles(None),roles(Some("LANDMARKS")),roles(Some("STATUS_ANNOUNCEMENTS")),vec!["separator".into()]];
    let mut random=Random(0x6578_6163_745f_726f);
    let mut tokens = tables[0].clone();
    tokens.extend(["", "tabindex", "none", "button", "region\0", "dialog", "img", "heading", "Λ", "row"]
                  .map(String::from));
    let first=p.strings.len() as u32;
    let whitespace = [" ", "  ", "\r\n", "\t", "\x0c", "\x0b", "\u{a0}", "\0", ""];
    for _ in 0..512 {
        let mut list=String::new();
        for _ in 0..random.index(7) {
            list.push_str(whitespace[random.index(whitespace.len())]);
            let item=&tokens[random.index(tokens.len())];
            if random.index(2)==0 { list.push_str(item) } else { list.push_str(&item.to_ascii_uppercase()) }
        }
        list.push_str(whitespace[random.index(whitespace.len())]);
        p.strings.push(list);
    }
    p.strings.push(format!("{} region", "a".repeat(65536)));
    p.bindings.to_mut().truncate(1);
    p.nodes.to_mut().truncate(1);
    p.handlers.truncate(1);
    p.handlers[0].event=EventKind::Key;
    let node=&mut p.nodes.to_mut()[0];
    node.handlers.start=0;
    node.handlers.len=1;
    node.bindings.start=0;
    node.bindings.len=1;
    let row=&mut p.bindings.to_mut()[0];
    row.kind=BindingKind::Prop;
    row.id=21;
    row.expr=Code {offset:0,len:0};
    let mut v=views::project(&p);
    let mut hits=[0;4];
    let mut checked=0;
    for turn in 0..1_000_000 {
        let seed=random.0;
        let pool=p.code.to_mut();
        pool.clear();
        for _ in 0..random.index(9) {
            match random.index(8) {
                0 => { pool.push(0);pool.extend(random.0.to_le_bytes()); }
                1 => pool.extend([1,random.index(256) as u8]),
                2 => pool.push(40),
                3 => pool.push(7),
                _ => { pool.push(2); pool.extend((first+random.index(512) as u32).to_le_bytes()); }
            }
        }
        if turn%100003==0 {
            pool.clear();
            pool.push(2);
            pool.extend((first+512).to_le_bytes());
        } else if turn%3==0 {
            pool.push(turn as u8);
        }
        if random.index(4)==0 {pool.truncate(random.index(pool.len()+1));}
        let code=Code {offset:0,len:pool.len() as u32};
        p.bindings.to_mut()[0].expr=code;
        v.bindings[7..11].copy_from_slice(&code.len.to_le_bytes());
        let actual=[
            k::at_selection_accessibility(&v.bindings,&p.code,&v.spans,&v.text).unwrap(),
            k::at_selection_landmarks(&v.bindings,&p.code,&v.spans,&v.text).unwrap(),
            k::at_selection_status_announcements(&v.bindings,&p.code,&v.spans,&v.text).unwrap(),
            k::at_selection_separator_keys(&v.nodes,&v.bindings,&v.events,&p.code,&v.spans,&v.text).unwrap(),
        ];
        for (i,words) in tables.iter().enumerate() {
            let expected=names_role(&p,code,words);
            assert_eq!(actual[i],expected,"turn={turn} seed={seed:#x} query={i} code={:?}",p.code);
            hits[i]+=usize::from(expected);
        }
        checked+=1;
    }
    (checked,hits)
}
