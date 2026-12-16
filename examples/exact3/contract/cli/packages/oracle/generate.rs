use super::*;
use exact_kernel_style::PropId;
use exact_plan::{BindingKind, Opcode, bytecode::instructions};
include!("generated_ref.rs");

struct Seed(u64);

impl Seed {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as u32
    }
    fn pick<'a, T>(&mut self, options: &'a [T]) -> &'a T {
        &options[self.next() as usize % options.len()]
    }
    fn name(&mut self) -> String {
        let head = *self.pick(&[
            "",
            "a",
            "A_",
            "ü",
            "👀",
            "☃",
            "/",
            "@exact/",
            "z",
            "a\n",
            "'",
            "\0",
            "x\\",
            "日本語",
            " ",
            ".",
            "..",
        ]);
        let n = self.next();
        if n & 7 == 0 {
            head.to_owned()
        } else {
            format!("{head}{:x}", n % 0x10000)
        }
    }
    fn ty(&mut self) -> String {
        let mut t = self
            .pick(&[
                "number",
                "bytes",
                "string",
                "string|bytes",
                "A",
                "bool",
                "unit",
                "handler",
                "handle<X>",
                "json<string>",
                "json<bytes>",
                "shape-name",
                "enum<a|b>",
                "enum<a|>",
                "color",
                "strings-key",
                "any",
                "",
            ])
            .to_string();
        for _ in 0..self.next() % 7 {
            t = match self.next() % 10 {
                0 => format!("option<{t}>"),
                1 => format!("{t}[]"),
                2 => format!("json<{t}>"),
                3 => format!("enum<{}|{t}>", self.name()),
                4 => format!("{t}\n"),
                5 => format!("option<{t}"),
                6 => format!("\u{2003}{t}\u{85}"),
                7 => format!("{}{}", t, char::from_u32(self.next() % 128).unwrap()),
                8 => format!("{t}{}", self.name()),
                _ => format!("option<{t}[]>"),
            }
        }
        t
    }
}

fn bytes(status: i64, buf: &[u8]) -> &[u8] {
    assert!(status >= 0, "unexpected ABI status {status}");
    &buf[..status as usize]
}

fn placed(s: &mut Seed, i: u32) {
    let mut data = [0u8; 16];
    for b in &mut data {
        *b = s.next() as u8;
    }
    let kind = if i % 17 == 0 {
        BindingKind::Style
    } else {
        BindingKind::Prop
    };
    let property = PropId::NativeViewModuleName as u16;
    let id = if i % 13 == 0 {
        s.next() as u16
    } else {
        property
    };
    let length = match i % 5 {
        0 => {
            data[0] = i.wrapping_div(5) as u8;
            6
        }
        1 => {
            data[0] = Opcode::Str as u8;
            data[5] = Opcode::Return as u8;
            6
        }
        2 => {
            data[0] = Opcode::Str as u8;
            data[5] = i.wrapping_div(5) as u8;
            6
        }
        _ => s.next() as usize % 17,
    };
    let body = &data[..length];
    let expected = if kind != BindingKind::Prop || id != property {
        -1
    } else {
        match instructions(body).collect::<Result<Vec<_>, _>>().as_deref() {
            Ok([value, end]) if value.op == Opcode::Str && end.op == Opcode::Return => {
                value.args[0] as i64
            }
            _ => -1,
        }
    };
    assert_eq!(
        placed_k::cli_placed(kind as u32, id.into(), body).unwrap(),
        expected,
        "placed {i} {body:?}"
    );
}

fn permissions(s: &mut Seed, i: u32, d: &mut [u64], b: &mut [u8], out: &mut [u8]) {
    let word = s.name();
    let names = ["", "b", "a", word.as_str()];
    let mut rows = Vec::new();
    for _ in 0..s.next() % 5 {
        let name = s.pick(&names);
        let target = *s.pick(&["t", "u", "", word.as_str()]);
        let next = s.pick(&names);
        let a = s.pick(&names);
        rows.push(match s.next() % 7 {
            0 => json!({"name":name,"grantedBy":next}),
            1 => json!({"name":name,"requires":{(target):[next,a]}}),
            2 => json!({"name":name,"grantedBy":next,"requires":{(target):[false,a],"ios":[next]}}),
            3 => json!({"name":false,"requires":{"":null}}),
            4 => json!(null),
            5 => json!({"name":name,"grantedBy":false,"requires":{"t":[a]}}),
            _ => json!({"name":name,"requires":{"t":[next],"u":[a]}}),
        });
    }
    assert_eq!(
        generated_shapes::acyclic(&rows),
        permission_reference::acyclic(&rows),
        "typed permissions {i} {rows:?}"
    );
    let src = serde_json::to_vec(&rows).unwrap();
    let reference = permission_reference::acyclic(&rows)
        .err()
        .unwrap_or_default();
    let n = cycle_k::cli_acyclic(&src, d, b, out).unwrap();
    assert_eq!(
        bytes(n, out),
        reference.as_bytes(),
        "permissions {i} {rows:?}"
    );
}

fn provider(s: &mut Seed, i: u32, buf: &mut [u8]) {
    let package = s.name();
    let part = s.name();
    let key = match s.next() % 4 {
        0 => String::new(),
        1 => ".".to_owned(),
        _ => format!("./{part}"),
    };
    let (status, result) = match selected_owner(&package, (!key.is_empty()).then_some(&key)) {
        Ok(v) => (1, v),
        Err(v) => (2, v),
    };
    let n = provider_k::cli_exported_owner(package.as_bytes(), key.as_bytes(), buf).unwrap();
    assert_eq!(n, result.len() as i64 + 1, "owner {i} {package:?} {key:?}");
    assert_eq!(
        (buf[0], &buf[1..n as usize]),
        (status, result.as_bytes()),
        "owner {i} {package:?} {key:?}"
    );
    let target = format!(
        "{}{}{}",
        s.pick(&["./", "./p/", "../", "/", ""]),
        s.pick(&["", ".", "..", "...", part.as_str()]),
        s.pick(&[
            "/exact.json",
            "exact.json",
            "//exact.json",
            "/file",
            "/exact.json"
        ])
    );
    let (status, result) = match candidate(&key, &target) {
        Ok(None) => (0, String::new()),
        Ok(Some(v)) => (1, v),
        Err(v) => (2, v),
    };
    let n = provider_k::cli_endorsed(key.as_bytes(), target.as_bytes(), buf).unwrap();
    assert_eq!(n, result.len() as i64 + 1, "export {i} {key:?} {target:?}");
    assert_eq!(
        (buf[0], &buf[1..n as usize]),
        (status, result.as_bytes()),
        "export {i} {key:?} {target:?}"
    );
    let kind = *s.pick(&[
        "implementation",
        "interface",
        "",
        part.as_str(),
        "implementation",
    ]);
    let text = json!({"name":package,"kind":kind,"key":key}).to_string();
    let digest = if kind == "implementation" {
        contract::plan_digest(text.as_bytes())
    } else {
        String::new()
    };
    let n = provider_k::cli_provider_digest(kind.as_bytes(), text.as_bytes(), buf).unwrap();
    assert_eq!(bytes(n, buf), digest.as_bytes(), "digest {i} {text:?}");
}

fn query(
    op: u32,
    i: u32,
    raw: &str,
    arg: &str,
    expected: Result<String, String>,
    d: &mut [u64],
    b: &mut [u8],
    out: &mut [u8],
) {
    let n = reader_k::cli_package_query(op, raw.as_bytes(), arg.as_bytes(), d, b, out)
        .unwrap_or_else(|e| panic!("op {op} case {i} {raw:?} {arg:?} {e:?}"));
    let (status, text) = match expected {
        Ok(v) => (0, v),
        Err(v) => (1, v),
    };
    assert!(n > 0, "op {op} case {i} {raw:?} {arg:?} status {n}");
    let got = &out[1..n as usize];
    let needed = if matches!(op, 2 | 4) {
        let names: Vec<String> = serde_json::from_str(&text).unwrap();
        let mut v = vec![];
        for name in names {
            v.extend((name.len() as u32).to_le_bytes());
            v.extend(name.as_bytes());
        }
        v
    } else {
        text.into_bytes()
    };
    assert_eq!(
        (out[0], got),
        (status, needed.as_slice()),
        "op {op} case {i} {raw:?} {arg:?}"
    );
}

fn readers(s: &mut Seed, i: u32, ty: &str, d: &mut [u64], b: &mut [u8], out: &mut [u8]) {
    let name = s.name();
    let other = s.name();
    let agent = match s.next() % 8 {
        0 => json!(null),
        1 => json!([&name, false, 1.5, null]),
        2 => json!({(&name):null}),
        _ => json!({(&name):ty,"b":"string"}),
    };
    typed_generate::extra(i, ty, &name, &other);
    assert_eq!(
        generated_shapes::words(&agent),
        declaration::agent_words(&agent),
        "typed agent {i} {agent}"
    );
    query(
        0,
        i,
        &agent.to_string(),
        "",
        declaration::agent_words(&agent),
        d,
        b,
        out,
    );
    let scheme = *s.pick(&["app", "foo", "http", "a-b", "a0", "a:", "", name.as_str()]);
    let mut image = json!({"scheme":scheme,"grants":[name]});
    match s.next() % 6 {
        0 => image["owned"] = json!({(&other):false}),
        1 => image["grants"] = json!([]),
        2 => image["permission"] = json!(null),
        3 => image["grants"] = json!([name, 1]),
        4 => image["owned"] = json!({(&other):name}),
        _ => {}
    }
    assert_eq!(
        generated_shapes::images(image.as_object().unwrap()),
        declaration::images(&image).map(|_| ()),
        "typed images {i} {image}"
    );
    query(
        1,
        i,
        &image.to_string(),
        "",
        declaration::images(&image),
        d,
        b,
        out,
    );
    let kind = *s.pick(&[
        "interface",
        "module-schema",
        "implementation",
        "interface",
        "",
    ]);
    let mut doc = json!({"name":name,"kind":kind,"dependencies":{(&name):1,(&other):false},"views":{(&name):null}});
    if i % 7 == 1 {
        doc["dependencies"] = json!([]);
    }
    if i % 5 == 1 {
        doc["views"] = json!([name]);
    }
    let mut raw = doc.to_string();
    if i % 5 == 0 {
        raw.push(char::from_u32((i / 5) % 128).unwrap());
    }
    if i % 13 == 0 {
        raw.pop();
    }
    query(
        2,
        i,
        &raw,
        "",
        Ok(json!(dependencies(&raw)).to_string()),
        d,
        b,
        out,
    );
    query(
        3,
        i,
        &raw,
        &name,
        Ok(standard(&raw, &name).to_string()),
        d,
        b,
        out,
    );
    let members = match s.next() % 5 {
        0 => json!([name, other]),
        1 => json!({(&name):{"over":other,"field":"f"}}),
        2 => json!([true, other]),
        3 => json!({(&name):other,"a":name}),
        _ => json!(false),
    };
    let group = json!({"groups":{(&other):members}});
    let src = group.to_string();
    assert_eq!(
        generated_shapes::members(&group, &other),
        implementation::group_members(&group, &other),
        "typed members {i} {group}"
    );
    query(
        4,
        i,
        &src,
        &other,
        Ok(json!(implementation::group_members(&group, &other)).to_string()),
        d,
        b,
        out,
    );
    let mut file = File::default();
    let declared = if i % 3 == 0 { &name } else { &other };
    file.modules.push(declaration::entry(declared));
    let valid = implementation::groups(&group, &file).map(|_| String::new());
    assert_eq!(
        generated_shapes::groups(&group, [declared.as_str()].into_iter()),
        valid.clone().map(|_| ()),
        "typed groups {i} {group}"
    );
    query(5, i, &src, &json!([declared]).to_string(), valid, d, b, out);
    let mut schema =
        json!({"schemaVersion":1,"name":name,"operations":[{"name":other,"slice":name}]});
    match s.next() % 6 {
        0 => schema["schemaVersion"] = json!(2),
        1 => schema["operations"][0]["slice"] = json!(false),
        2 => schema["operations"][0]["name"] = json!(false),
        3 => schema["name"] = json!(false),
        4 => schema["operations"] = json!([]),
        _ => {}
    }
    let raw = schema.to_string();
    let expected = answer(6, &raw, &other);
    assert_eq!(
        typed_generate::schema(&schema, &other),
        expected,
        "typed schema {i} {raw}"
    );
    assert_eq!(
        generated_shapes::request(&name, &other),
        request(&name, &other)
    );
    query(6, i, &raw, &other, expected, d, b, out);
    assert_eq!(
        generated_shapes::extension(&name),
        views::extension(&name),
        "typed extension {i} {name:?}"
    );
    query(
        7,
        i,
        &json!(name).to_string(),
        "",
        Ok(views::extension(&name)),
        d,
        b,
        out,
    );
    let package = format!("{}{}", s.pick(&["local/", "@exact/", ""]), name);
    let selected = *s.pick(&[Some(&*package), None, Some(&*other)]);
    let pinned = i % 2 == 0;
    doc["name"] = json!(package);
    let expected = identity(
        &doc,
        selected,
        if pinned {
            Origin::Pinned(String::new())
        } else {
            Origin::Other
        },
    );
    assert_eq!(
        generated_shapes::identity(&doc, selected, pinned),
        expected.clone().map(|_| ()),
        "typed identity {i} {doc}"
    );
    query(
        8,
        i,
        &json!([doc, selected, pinned]).to_string(),
        "",
        expected,
        d,
        b,
        out,
    );
    let result = merged(&name, selected, &other)
        .map(str::to_owned)
        .map_err(|e| e.message);
    assert_eq!(
        generated_shapes::merge(&name, selected, &other),
        result,
        "typed merge {i} {name:?} {selected:?} {other:?}"
    );
    query(
        9,
        i,
        &json!([name, selected, other]).to_string(),
        "",
        result,
        d,
        b,
        out,
    );
}

fn check_shape(s: &mut Seed, i: u32, ty: &str) {
    let name = s.name();
    let field = match s.next() % 7 {
        0 => json!({"type":"path","list":true}),
        1 => json!({"type":"path","or":"text"}),
        2 => json!(false),
        3 => json!({"type":ty}),
        _ => json!(ty),
    };
    let doc = match i % 7 {
        0 => json!({"shapes":null}),
        1 => json!({"shapes":{(&name):[ty]}}),
        2 | 3 => json!({"shapes":{(&name):{"record":{(&name):field}}}}),
        _ => json!({"shapes":{(&name):{(&name):field,"q":"string"}}}),
    };
    let span = Span::at(1, 0, 0, i);
    let got = generated_shapes::shapes(&serde_json::to_vec(&doc).unwrap(), span);
    assert_eq!(got, declaration::shape_input(&doc, span), "shape {i} {doc}");
}

pub fn run() {
    if std::env::args().nth(1).as_deref() == Some("signature") {
        return typed_generate::cases();
    }
    let count: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = Seed(1133011);
    let mut d = vec![0; 16384];
    let mut b = vec![0; 8192];
    let mut out = vec![0; 8192];
    println!("transport {}", boundaries::run(&mut d, &mut b, &mut out));
    let mut done = 0;
    for i in 0..count {
        let ty = seed.ty();
        assert_eq!(
            json_k::cli_is_json(ty.as_bytes()).unwrap(),
            json_reference::is_json(&json!(ty)),
            "is_json {i} {ty:?}"
        );
        assert_eq!(
            json_k::cli_json_holds(ty.as_bytes()).unwrap(),
            json_reference::json_holds(&ty),
            "holds {i} {ty:?}"
        );
        capture_generate::exercise(i, &seed.name(), &ty);
        placed(&mut seed, i);
        permissions(&mut seed, i, &mut d, &mut b, &mut out);
        provider(&mut seed, i, &mut out);
        readers(&mut seed, i, &ty, &mut d, &mut b, &mut out);
        check_shape(&mut seed, i, &ty);
        done += 1;
    }
    println!("{done}");
}
