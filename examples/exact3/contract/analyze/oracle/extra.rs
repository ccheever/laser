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

// Consumers can construct a Checked by hand. Start with sound type and
// span tables, then introduce two simultaneous errors to check ordering.
pub fn diagnostics() {
    use contract_syntax::*;
    let template=parse("component App\n  state n = 0\n  action drag(x: number, y: number)\n    n = x\n  view\n    button \"go\" press=drag(1, 2)\n    Child(label=\"hi\")\ncomponent Child\n  props\n    label: string\n  view\n    text label\n").unwrap();
    for k in 0..10 {
        let mut f=template.clone();
        let base=contract_types::check(&template,|_|false).unwrap();
        let (mut types,mut expanded)=(base.types,base.expanded);
        let at=f.components[0].span;
        if k==0 || k==1 {
            let prop=f.components[1].props[0].clone();
            f.components[0].props.push(prop.clone());
            expanded.root.props.push(prop);
            types.components[0].props.push(contract_types::Ty::String);
        }
        if k==2 || k==3 || k==4 {
            if let Node::Use{name,args,..}=&mut f.components[0].view[1] {
                if k==2 {*name="Absent".into()} else {args.push(args[0].clone())}
            }
        }
        let mut button=f.components[0].view[0].clone();
        if let Node::Element{attrs,..}=&mut button {
            let attr=&mut attrs[0];
            match k {
                4|5=>attr.value=Expr::Bool(false,at),
                6|7=>{
                    attr.name="reorderdrop".into();
                    attr.value=Expr::Ident("drag".into(),at);
                }
                _=>{
                    attr.name="action".into();
                    attr.value=Expr::Str("game".into(),at);
                }
            }
        }
        f.components[0].view[0]=button.clone();
        expanded.root.view[0]=button;
        if k%2==1 {
            let clock=Expr::Call("performanceNow".into(),vec![],at);
            let seq=Sequence{name:"intro".into(),gate:Some(clock.clone()),key:None,tracks:clock.clone(),options:vec![("bpm".into(),clock,at)],ended:None,span:at};
            expanded.root.sequences.push(seq.clone());
            f.components[0].sequences.push(seq);
        }
        if k==0 {f.components.clear()}
        let ck=contract_types::Checked{file:&f,types,expanded};
        let d=Doc::checked(&ck);
        emit(7,&d,ca::check_all(&ck).err().unwrap_or_default());
        emit(8,&d,ca::check(&ck).err().into_iter().collect());
    }
}
