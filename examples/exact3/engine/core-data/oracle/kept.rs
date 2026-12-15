fn kept_cases() {
    use exact_core_data::kept::*;
    for (i, s) in [
        "",
        " \t ",
        " \tW/\"abc\"\u{2003}",
        "f\nx",
        "a\u{7f}",
        "é",
        "\u{85}x\u{a0}",
        &"x".repeat(512),
        &"x".repeat(513),
    ]
    .into_iter()
    .enumerate()
    {
        let expected = valid_validator(s).map_or(0, |t| {
            let a = s.find(&t).unwrap();
            ((a as u64) << 32) | ((a + t.len()) as u64)
        });
        println!(
            "pub fn test_cd_validator_{i}() -> bool:\n\treturn cd_valid_validator({})=={expected}",
            kbytes(s.as_bytes())
        );
    }
    for (i, (name, value)) in [
        ("Cache-Control", "public, No-store = 1"),
        ("Vary", "x,* "),
        ("Vary", "*=a"),
        ("cache-control", "private,no-storeX"),
        ("x", "no-store"),
        ("cache-control", "no-store"),
    ]
    .into_iter()
    .enumerate()
    {
        let h = [(name.into(), value.into())];
        let flags = says_no_store(&h) as u32 + 2 * says_vary_star(&h) as u32;
        println!("pub fn test_cd_keep_{i}() -> bool:\n\treturn cd_forbids_keep(name: {}, value: {})=={flags}",kbytes(name.as_bytes()),kbytes(value.as_bytes()));
    }
    let mut b = PlanBuilder::new(0, 0);
    let num = b.primitive(TypeKind::Number);
    let source = b.source("load", &[], num);
    b.fetch(source, "GET", "/foo", "", &[], &[], "", "", "");
    let resource = b.resource("feed", "load", &[], num, None);
    b.set_resource_keep(resource);
    let p = b.plan();
    let text = |v: &str| Value::str(v);
    let kind_name = p.str(p.type_(num).name);
    let type_print = Value::list(vec![
        Value::Number(0.),
        text(kind_name),
        Value::Number(0.),
        Value::Bool(false),
        Value::Number(0.),
    ]);
    let declaration = Value::list(vec![
        text("load"),
        text("GET"),
        text("/foo"),
        text(""),
        Value::list(vec![]),
        Value::list(vec![]),
        text(""),
        text(""),
        text(""),
        type_print,
        Value::list(vec![]),
    ])
    .to_bytes();
    for (i, account) in ["", "a"].into_iter().enumerate() {
        let mut image = KeptImage::for_account(account.into());
        let key = request_key_scoped(p, 0, &[], Some(account)).unwrap();
        let value = Value::Number(42.);
        let bytes = value.to_bytes();
        assert!(image.record_with_validators(p, 0, key, value, Some("tag".into()), None));
        let wire = image.encode();
        let acc = kbytes(account.as_bytes());
        println!("pub fn test_cd_image_{i}() -> bool:\n\tvar dst: FixedArray[u8, 256]=fixed_new()\n\tvar key: FixedArray[u8, 32]=fixed_new()\n\tif not cd_request_key_scoped(declaration: {}, account: {acc}, secret: false, edit scratch: dst.as_mut_slice(), edit key: key.as_mut_slice()): return false\n\tif not key.as_slice().eq_at(0, {}): return false\n\tlet pos=cd_kept_begin(account: {acc}, edit dst: dst.as_mut_slice())\n\tlet n=cd_kept_append(edit dst: dst.as_mut_slice(), pos:, count_at: pos-2, name: b\"feed\", key: key.as_slice(), etag: b\"tag\", modified: b\"\", value: {})\n\treturn n=={} and dst.as_slice().eq_at(0, {})",kbytes(&declaration[5..]),kbytes(&key),kbytes(&bytes),wire.len(),kbytes(&wire));
        for (j, sz) in [0, 7, wire.len() - 1, wire.len()].into_iter().enumerate() {
            let expected =
                KeptImage::decode_for_account(p, &wire[..sz], image.account_key.as_deref())
                    .map_or(u32::MAX, |i| u32::try_from(i.entries.len()).unwrap());
            println!("pub fn test_cd_decode_{i}_{j}() -> bool:\n\tvar rows: FixedArray[u32, 5]=fixed_new()\n\treturn cd_kept_decode(s: {}, account: {acc}, scoped: {}, edit rows: rows.as_mut_slice())=={expected}",kbytes(&wire[..sz]),i==1);
        }
    }
}

fn images() {
    use exact_core_data::kept::*;
    let mut b=PlanBuilder::default();
    let n=b.primitive(TypeKind::Number);
    let list=b.list_with_maximum(n,std::num::NonZeroU32::new(1));
    let ty=b.record("Body",&[("xs",list)]);
    let source=b.source("load",&[],ty);
    b.fetch(source,"GET","/foo","",&[],&[],"","","");
    let r=b.resource("feed","load",&[],ty,None);
    b.set_resource_keep(r);
    let p=b.plan();
    let (types,fields,mut names)=tables(p);
    let resources=[u32::try_from(names.len()).unwrap(),ty.0,5,0];
    names.extend(4u32.to_le_bytes());
    names.extend(b"feed");
    let init=array("types",&types)+&array("fields",&fields)+&array("resources",&resources);
    let number=Value::Number(42.);
    for (i,xs) in [vec![],vec![number.clone()],vec![number.clone(),number],vec![Value::Bool(true)],vec![Value::Number(f64::INFINITY)]].into_iter().enumerate() {
        let mut image=KeptImage::default();
        let value=Value::record(vec![Value::list(xs)]);
        assert!(image.record(p,0,[1;32],value));
        let wire=image.encode();
        let count=KeptImage::decode(p,&wire).map_or(u32::MAX,|image|u32::try_from(image.entries.len()).unwrap());
        println!("pub fn test_cd_typed_image_{i}() -> bool:\n{init}\tvar rows: FixedArray[u32, 5]=fixed_new()\n\tif not cd_has_kept_declared(resources.as_slice()): return false\n\treturn cd_decode_for_account(s: {}, account: b\"\", scoped: false, types: types.as_slice(), fields: fields.as_slice(), resources: resources.as_slice(), names: {}, edit rows: rows.as_mut_slice())=={count}",kbytes(&wire),kbytes(&names));
    }
}

fn sorted_store(){
    use exact_core_data::kept::*;
    let mut b=PlanBuilder::default();
    let ty=b.primitive(TypeKind::Number);
    let source=b.source("get",&[],ty);
    b.fetch(source,"GET","/data","",&[],&[],"","","");
    for name in ["z","a"]{
        let r=b.resource(name,"get",&[],ty,None);
        b.set_resource_keep(r);
    }
    let p=b.plan();
    let mut image=KeptImage::default();
    let mut names=vec![];
    let mut resources=vec![];
    let mut lines=String::new();
    for (i,name) in ["z","a"].iter().enumerate(){
        resources.extend([u32::try_from(names.len()).unwrap(),ty.0,5,0]);
        names.extend(1u32.to_le_bytes());
        names.extend(name.as_bytes());
        let key=[u8::try_from(i).unwrap();32];
        // Dirty writes use structural Value equality, including nested numbers.
        let mut values=vec![Value::Number(i as f64), Value::Number(i as f64)];
        if i==0 {
            values.push(Value::Number(-0.0));
            for n in [0.0,-0.0,1.0,f64::NAN,f64::NAN,f64::INFINITY,f64::INFINITY] {
                values.push(Value::record(vec![Value::str("a"),Value::Bool(true),
                    Value::list(vec![Value::Number(n)])]));
            }
            values.push(Value::Number(0.0));
        }
        for value in values {
            let changed=image.record(p,i,key,value.clone());
            lines+=&format!("\tif cd_store_record(edit entries:, edit bytes:, names:, resources: resources.as_slice(), index: {i}, account: false, key: {}, value: {}, etag: b\"\", modified: b\"\")!={changed}: return false\n",kbytes(&key),kbytes(&value.to_bytes()));
        }
    }
    for tag in [" a ","a","other"] {
        let changed=image.update_validators(p,0,[0;32],&[("etag".into(),tag.into())]);
        lines+=&format!("\tif cd_update_validators(edit entries:, edit bytes:, names:, name: 0, key: {}, etag: b\"{tag}\", modified: b\"\")!={changed}: return false\n",kbytes(&[0;32]));
    }
    let wire=image.encode();
    let removed=image.remove_resource(p,1);
    let final_wire=image.encode();
    println!("pub fn test_cd_store() -> bool:\n\tvar entries: Arena[CdEntry]=arena_new(0)\n\tvar bytes: Arena[u8]=arena_new(0)\n\tvar dst: FixedArray[u8, 256]=fixed_new()\n\tvar after: FixedArray[u8, 256]=fixed_new()\n\tlet names={}\n{}{}\tif cd_store_encode(entries:, bytes:, names:, account: b\"\", edit dst: dst.as_mut_slice())!={}: return false\n\tif not dst.as_slice().eq_at(0, {}): return false\n\tif cd_remove_resource(edit entries:, names:, name: 5)!={removed}: return false\n\tif cd_store_encode(entries:, bytes:, names:, account: b\"\", edit dst: after.as_mut_slice())!={}: return false\n\treturn after.as_slice().eq_at(0, {})",kbytes(&names),array("resources",&resources),lines,wire.len(),kbytes(&wire),final_wire.len(),kbytes(&final_wire));
}
fn declarations(){
    use exact_core_data::kept::request_key_scoped;
    for (i,secret) in [false,true].into_iter().enumerate() {
        let mut b=PlanBuilder::new(0,0);
        let n=b.primitive(TypeKind::Number);
        let src=b.source("load",&[],n);
        let token=if secret{"{secret:key}"}else{"x"};
        b.fetch(src,"GET","/foo","",&["q"],&[("h",token)],"","","");
        let r=b.resource("feed","load",&[],n,None);
        b.set_resource_keep(r);
        let p=b.plan();
        let mut names=vec![];
        let mut put=|s:&str|{
            let id=u32::try_from(names.len()).unwrap();
            names.extend((u32::try_from(s.len()).unwrap()).to_le_bytes());
            names.extend(s.as_bytes());
            id
        };
        let types=[0,put(p.str(p.type_(n).name)),u32::MAX,0,0,0];
        let ids=["load","GET","/foo","","","",""].map(&mut put);
        let params=["q",""].map(&mut put);
        let headers=["h",token].map(&mut put);
        let init=array("types",&types)+&array("ids",&ids)+&array("params",&params)+&array("headers",&headers);
        let args=vec![Value::Number(17.)];
        for (j,account) in ["","abc"].into_iter().enumerate(){
            let expected=request_key_scoped(p,0,&args,Some(account));
            let assertion=match expected{
                Some(key)=>format!("ok and key.as_slice().eq_at(0, {})",kbytes(&key)),
                None=>"not ok".into()
            };
            println!("pub fn test_cd_declaration_{i}_{j}() -> bool:\n{init}\tvar roots: FixedArray[u32, 1]=fixed_new()\n\tvar wire: FixedArray[u8, 512]=fixed_new()\n\tvar printed: FixedArray[u8, 128]=fixed_new()\n\tvar key: FixedArray[u8, 32]=fixed_new()\n\tlet ok=cd_request_key(names: {}, declaration: ids.as_slice(), params: params.as_slice(), headers: headers.as_slice(), types: types.as_slice(), fields: roots.as_slice(), roots: roots.as_slice(), arguments: {}, account: {}, edit printed: printed.as_mut_slice(), edit wire: wire.as_mut_slice(), edit key: key.as_mut_slice())\n\treturn {assertion}",kbytes(&names),kbytes(&Value::list(args.clone()).to_bytes()),kbytes(account.as_bytes()));
        }
    }
}
