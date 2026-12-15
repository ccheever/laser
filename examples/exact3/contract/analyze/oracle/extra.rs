use super::{ca, emit, Doc};

pub fn checked(source: &str) {
    let file = contract_syntax::parse(source).unwrap();
    let ck = contract_types::check(&file, |_| false).unwrap();
    emit(7,&Doc::checked(&ck),ca::check_all(&ck).err().unwrap_or_default());
}

pub fn cases() {
    for cap in ["http(\"https://api.example.test\")","http(\"https://other.test\")", "storage", "http(\"http://api.example.test:80\")"] {
        for url in ["https://API.example.test:443/notes/1","http://api.example.test:80/notes","https://user@example.test/path","ftp://api.example.test/file","https:///none"] {
            checked(&format!(r#"app App uses [{cap}]
source oneNote() as shape number
  url "{url}"
component App
  resource first = oneNote() as shape number
  view
    text "Notes"
"#))
        }
    }
}

// The public Checked fields allow consumers to pass mismatched projections.
// Take the panic text from the stock crate for both public entry points.
fn panics(ck:&contract_types::Checked<'_>) {
    for op in [7,8] {
        let old=std::panic::take_hook();
        std::panic::set_hook(Box::new(|_|{}));
        let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
            if op==7 {drop(ca::check_all(ck))}else{drop(ca::check(ck))}
        }));
        std::panic::set_hook(old);
        let payload=result.expect_err("expected a malformed Checked panic");
        let message=payload.downcast_ref::<String>().map(String::as_str)
          .or_else(||payload.downcast_ref::<&str>().copied()).unwrap();
        let mut v=vec![255];
        v.extend(message.as_bytes());
        println!("{op}:{}:{}",super::hex(&Doc::checked(ck).data),super::hex(&v));
    }
}

pub fn malformed() {
    use contract_syntax::*;
    let f=parse("component App\n  state n = 0\n  state k = 0\n  derive d = n\n  resource feed = fetch() as shape number\n  mutation saved as shape string\n  action act\n    n = 1\n  view\n    button \"go\" press=act\n").unwrap();
    for k in 0..7 {
        let mut ck=contract_types::check(&f,|_|false).unwrap();
        let t=&mut ck.types.components[0];
        match k {
            0=>ck.types.components.clear(),
            1=>t.slots.clear(),
            2=>t.derives.clear(),
            3=>t.resources.clear(),
            4=>t.mutations.clear(),
            5=>t.actions.clear(),
            _=>{t.slots.truncate(1);t.actions.clear()}
        }
        panics(&ck);
    }
    let mut f=parse("component App\n  state n = 0\n  action act\n    n = 1\n  view\n    Child(cb=act)\ncomponent Child\n  props\n    cb: action\n  view\n    button \"go\" press=cb\n").unwrap();
    let mut ck=contract_types::check(&f,|_|false).unwrap();
    ck.types.components[1].props.clear();
    panics(&ck);
    let ck=contract_types::check(&f,|_|false).unwrap();
    let (types,expanded)=(ck.types,ck.expanded);
    if let Node::Use{name,..}=&mut f.components[0].view[0]{*name="Missing".into()}
    panics(&contract_types::Checked{file:&f,types,expanded});
}

pub fn boundaries() {
    use contract_syntax::*;
    for arg in ["n", "sum", "1 - n", "1 % n", "true", "false", "n == 1", "flag && flag", "flag || flag", "!flag", "\"Hi\"", "n, 1 - n", "n, sum, flag", "1 + n", "n + n + 1", "\"a\" + \"b\""] {
        checked(&format!("component App\n  state n = 1\n  state flag = true\n  derive sum = n + 1\n  action go\n    n = 2\n  view\n    button \"go\" press=go({arg})\n"))
    }
    let src = "component App\n  mutation saved as shape string\n  state n = 1\n  action go\n    n = 2\n  action param(x: number)\n    n = x\n  action submit\n    send saved = keep(n)\n  view\n    text n\n";
    for mode in 0..3 {
        for target in ["go", "param", "missing", "submit"] {
            let mut f = parse(src).unwrap();
            let c = &mut f.components[0];
            let at = c.span;
            let gate = Some(Expr::Bool(true, at));
            match mode {
                0 => c.tasks.push(Task{name:"start".into(),kind:TaskKind::After,gate,key:None,timer:(Expr::Number(42.0,at),target.into(),at),options:vec![],span:at}),
                1 => c.sequences.push(Sequence{name:"finish".into(),gate,key:None,tracks:Expr::List(vec![],at),options:vec![],ended:Some((target.into(),at)),span:at}),
                _ => {
                    c.mutations[0].mode = MutationMode::Queue;
                    c.mutations[0].then = Some((target.into(),at));
                }
            }
            let e=expand(&f).unwrap();
            super::footprints::table(&f,&e);
            let original=parse(src).unwrap();
            let types=contract_types::check(&original,|_|false).unwrap().types;
            let ck=contract_types::Checked{file:&f,types,expanded:e};
            let d=Doc::checked(&ck);
            emit(7,&d,ca::check_all(&ck).err().unwrap_or_default());
            emit(8,&d,ca::check(&ck).err().into_iter().collect());
        }
    }
}
