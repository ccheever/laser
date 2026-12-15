fn tables(plan: &Plan) -> (Vec<u32>, Vec<u32>, Vec<u8>) {
    let mut types = Vec::new();
    let mut fields = Vec::new();
    let mut names = Vec::new();
    let mut offsets = std::collections::BTreeMap::new();
    let mut name = |id: exact_plan::StrId| {
        *offsets.entry(id.0).or_insert_with(|| {
            let at = u32::try_from(names.len()).unwrap();
            let text = plan.str(id);
            names.extend((u32::try_from(text.len()).unwrap()).to_le_bytes());
            names.extend(text.as_bytes());
            at
        })
    };
    for (i, t) in plan.types.iter().enumerate() {
        types.extend([
            t.kind as u32,
            name(t.name),
            t.elem.map_or(u32::MAX, |e| e.0),
            t.fields.start,
            t.fields.len,
            plan.list_maximum(TypesId(u32::try_from(i).unwrap())).map_or(0, |v| v.get()),
        ]);
    }
    for f in &plan.fields {
        fields.extend([name(f.name), f.ty.0]);
    }
    (types, fields, names)
}
fn array(name: &str, words: &[u32]) -> String {
    let mut init = format!(
        "\tvar {name}: FixedArray[u32, {}]=fixed_new()\n",
        words.len().max(1)
    );
    for (i, n) in words.iter().enumerate() {
        if *n != 0 {
            init += &format!("\t{name}[{i}]={n}\n");
        }
    }
    if words.is_empty() {
        init += &format!("\tlet empty_{name}={name}.as_slice().take(0)\n");
    }
    init
}
fn surfaces() {
    let mut b = PlanBuilder::new(0, 0);
    let n = b.primitive(TypeKind::Number);
    let s = b.primitive(TypeKind::String);
    let flag = b.primitive(TypeKind::Bool);
    let opt = b.option(s);
    let list = b.list_with_maximum(n, std::num::NonZeroU32::new(2));
    let ty = b.record(
        "Surface",
        &[("num", n), ("label", opt), ("ok", flag), ("xs", list)],
    );
    let key = b.constant(&Value::str("host"));
    b.source("exactSurface", &[s], ty);
    b.resource("screen", "exactSurface", &[key], ty, None);
    let p = b.plan();
    let (types, fields, names) = tables(p);
    let init = array("types", &types) + &array("fields", &fields);
    let mut facts = host::HostFacts::default();
    for (i, text) in [
        r#"{}"#,
        r#"{"num":1.5,"xs":[2,-3],"ok":true,"label":"\ud83d\udc3e"}"#,
        r#"{"ok":0}"#,
        r#"{"xs":[1,2,3]}"#,
        r#"{"x":true,"\u0078":false}"#,
        r#"{"label":null}"#,
        r#"{"num":1e500}"#,
        r#"{"x":1,}"#,
        r#"{"x":"\ud800"}"#,
        "[]",
        "{",
        "",
    ]
    .into_iter()
    .enumerate()
    {
        let valid = host::validate_surface_record(p, "host", text);
        facts.surfaces.insert("host".into(), text.into());
        let output = host::project(p, &p.resources[0], &facts);
        assert_eq!(valid, output.is_some());
        answer(&format!("surface_{i}"), &init, &format!("cd_project_surface(text: {}, types: types.as_slice(), fields: fields.as_slice(), names: {}, root: {}, absent: false, strict: false, edit dst: dst.as_mut_slice())",kbytes(text.as_bytes()),kbytes(&names),ty.0),output);
    }
    for (i, depth) in [1, 11, 12, 13, 63, 64].into_iter().enumerate() {
        let mut b = PlanBuilder::new(0, 0);
        let a = b.primitive(TypeKind::Number);
        let mut ty = a;
        for j in 0..depth {
            ty = if depth < 20 {
                b.record("Pair", &[("left", ty), ("right", ty)])
            } else {
                b.option(ty)
            };
            assert!(j < 100);
        }
        let p = b.plan();
        let (types, fields, _) = tables(p);
        let init = array("types", &types) + &array("fields", &fields);
        let view = if fields.is_empty() {
            "empty_fields"
        } else {
            "fields.as_slice()"
        };
        println!("pub fn test_cd_types_{i}() -> bool:\n{init}\treturn cd_stand_in_fits(types: types.as_slice(), fields: {view}, root: {})=={} and cd_same_type(types: types.as_slice(), fields: {view}, a: {}, b: {})=={}",ty.0,exact_core_data::stand_in_fits(p,ty),a.0,ty.0,exact_core_data::same_type(p,a,ty));
    }
}

fn selectors(){
    let mut b=PlanBuilder::default();
    let s=b.primitive(TypeKind::String);
    let n=b.primitive(TypeKind::Number);
    let ty=b.record("Value",&[("x",n)]);
    let arg=b.constant(&Value::str("host"));
    b.source("exactSurface",&[s],ty);
    b.resource("screen","exactSurface",&[arg],ty,None);
    let p=b.plan();
    let (types,fields,mut names)=tables(p);
    let r=&p.resources[0];
    let code=p.code(p.arg(r.args.iter().next().unwrap()).expr);
    let index=u32::from_le_bytes(code[1..5].try_into().unwrap()) as usize;
    let selectors=[u32::try_from(names.len()).unwrap(),r.each.len,r.args.len,0,u32::try_from(code.len()).unwrap(),r.ty.0];
    names.extend(12u32.to_le_bytes());
    names.extend(b"exactSurface");
    let mut strings=vec![0u32;index+1];
    strings[index]=u32::try_from(names.len()).unwrap();
    names.extend(4u32.to_le_bytes());
    names.extend(b"host");
    let init=array("types",&types)+&array("fields",&fields)+&array("selectors",&selectors)+&array("strings",&strings);
    for (i,(name,text)) in [("host","{}"),("host",r#"{"x":false}"#),("other",r#"{"x":false}"#),("other","[]")].into_iter().enumerate(){
        let read=host::plan_reads_surface(p,name);
        let valid=host::validate_surface_record(p,name,text);
        let args=format!("names: {}, code: {}, name: b\"{name}\"",kbytes(&names),kbytes(code));
        println!("pub fn test_cd_selector_{i}() -> bool:\n{init}\tvar dst: FixedArray[u8, 32]=fixed_new()\n\tif cd_plan_reads_surface(selectors: selectors.as_slice(), strings: strings.as_slice(), {args})!={read}: return false\n\treturn cd_validate_surface_record(selectors: selectors.as_slice(), strings: strings.as_slice(), types: types.as_slice(), fields: fields.as_slice(), {args}, text: {}, edit scratch: dst.as_mut_slice())=={valid}",kbytes(text.as_bytes()));
    }
}
