// Reproductions of the first audit. The reference checks every authored
// program before the analyzer is called.
use super::{ca, emit, Doc};
use contract_syntax::*;

fn both(ck: &contract_types::Checked<'_>) {
    let d=Doc::checked(ck);
    emit(7,&d,ca::check_all(ck).err().unwrap_or_default());
    emit(8,&d,ca::check(ck).err().into_iter().collect());
}
fn checked(src:&str) {
    let file=parse(src).unwrap_or_else(|e|panic!("{src} {e:?}"));
    let ck=contract_types::check(&file,|_|false).unwrap_or_else(|e|panic!("{src} {e:?}"));
    both(&ck);
}

pub fn cases() {
    for kind in ["Checkbox","DATE","checkbox","text","RANGE","RaDiO","FiLe","TIME","DATETIME-local"] {
        for event in ["Selection","InputEvent"] {
            for indirect in [false,true] {
                let view=if indirect {
                    format!("Child(cb=sel)\ncomponent Child\n  props\n    cb: action\n  view\n    input type=\"{kind}\" selectionchange=cb")
                } else {format!("input type=\"{kind}\" selectionchange=sel")};
                checked(&format!("component App\n  state n = 1\n  action sel(e: {event})\n    n = 2\n  view\n    {view}\n"))
            }
        }
    }
    for widget in ["input type=\"Checkbox\" change","input type=\"RANGE\" change","input type=\"Radio\" input","input type=\"File\" change","textarea markup=\"markdown\" select","textarea markup=\"none\" select","textarea select"]{
        checked(&format!("component App\n  state n = 1\n  action go\n    n = 2\n  view\n    {widget}=go(n)\n"))
    }
    for first in ["inner","middle","outer"] {
        checked(&format!("component App\n  mutation saved as shape string then done\n  state n = 1\n  action inner\n    send saved = keep(n)\n  action middle\n    inner()\n  action done\n    {first}()\n  action outer\n    middle()\n  view\n    text n\n"))
    }
    let header="fn twice(x: number) -> number = x + x\ncomponent App\n  state n = 1\n  state flag = true\n  state items = [\"hi\"]\n  state nums = [1, 2]\n  action go\n    n = 2\n  view\n    ";
    for arg in ["items.length","flag ? 1 : 2","[1, 2]","twice(n)","flag ? \"a\" : \"b\"","nums.length + 1","some(n)","\"a.b\"","\"a.b.c\"","\"e\u{301} \u{200b} \u{ad} end\"","\"\u{85}\u{a0}\u{2028}\u{feff}\u{e0001}\"","\"hello {n}\"","[\"a\", \"b\"]","some(\"a\")","[1, 2].length"] {
        checked(&format!("{header}button \"go\" press=go({arg})\n"));
    }
    checked(&format!("{header}for it in items key=it\n      button \"go\" press=go(it)\n"));
    let src=format!("{header}button \"go\" press=go(n)\n");
    for arg in ["\"a.b\"","some(n)","items.length","[1,2]"] {
        let mut file=parse(&src).unwrap();
        let sample=parse(&format!("{header}button \"go\" press=go({arg})\n")).unwrap();
        let ck=contract_types::check(&file,|_|false).unwrap();
        let (types,expanded)=(ck.types,ck.expanded);
        file.components[0].view=sample.components[0].view.clone();
        both(&contract_types::Checked{file:&file,types,expanded});
    }
    for key in ["Meta+a\\u{0}b","Meta+\\u{0}","Meta+\\u{0}b\\u{0}","Meta+a","Meta+PageUp"] {
        let f=parse(&format!("component App\n  view\n    button \"go\" aria-keyshortcuts=\"{key}\" action=\"fire\"\n")).unwrap();
        emit(15,&Doc::file(&f),ca::check_windows_shortcuts(&f));
    }
}

// Keep signatures and the expanded action bodies even where the
// typechecker itself would reject the event before analysis.
fn handler_case(src:&str) {
    let file=parse(src).unwrap_or_else(|e|panic!("{src} {e:?}"));
    let (head,_)=src.split_once("  view").unwrap();
    let good=parse(&format!("{head}  view\n    text n\n")).unwrap();
    let ck=contract_types::check(&good,|_|false).unwrap_or_else(|e|panic!("{src} {e:?}"));
    let (types,mut expanded)=(ck.types,ck.expanded);
    expanded.root.view=file.components[0].view.clone();
    let ck=contract_types::Checked{file:&file,types,expanded};
    emit(7,&Doc::checked(&ck),ca::check_all(&ck).err().unwrap_or_default())
}

pub fn handlers() {
    // Supply every event from the pinned type checker. Use an action
    // with extra parameters to force the full signature diagnostic.
    for name in ca::HANDLERS {
        for params in ["","(x: number, y: number, z: number)"] {
            let src=format!("component App\n  state n = 1\n  action go{params}\n    n = 2\n  view\n    button \"go\" {name}=go\n");
            handler_case(&src);
        }
        if let Some(record)=contract_types::event_record(name) {
            let count=*contract_types::handler_arity(name,0).unwrap().start();
            let mut ps=String::new();
            for i in 0..count {ps.push_str(&format!("x{i}: number, "))}
            handler_case(&format!("component App\n  state n = 1\n  action go({ps}ev: {record})\n    n = 2\n  view\n    button \"go\" {name}=go\n"));
        }
    }
    for handler in ["pan","panrelease","resize","heightrelease","detentrelease"] {
        handler_case(&format!("component App\n  state n = 1\n  action go(x: string, y: number)\n    n = 2\n  view\n    button \"go\" {handler}=go\n"));
    }
    for attr in ["input","change","select"] {
        for tag in ["input","select","textarea","textarea markup=\"markdown\""] {
            handler_case(&format!("component App\n  state n = 1\n  action go\n    n = 2\n  view\n    {tag} {attr}=go(n)\n"));
        }
    }
}

pub fn clock() {
    let mut f=parse("component App\n  resource feed = fetch(0) as shape number\n  view\n    text \"ok\"\n").unwrap();
    let at=f.components[0].span;
    for live in [false,true] {
        let body=if live {Expr::Ident("now".into(),at)} else {Expr::Number(0.,at)};
        f.components[0].resources[0].args[0]=Expr::Let{name:"now".into(),value:Box::new(Expr::Call("performanceNow".into(),vec![],at)),body:Box::new(body),span:at};
        emit(12,&Doc::file(&f),ca::resource_clock_warnings(&f));
    }
    for arg in ["clock()","wrapper()","plain()","later","earlier","performanceNow()","n","later+n","1"] {
        let f=parse(&format!("fn wrapper() -> number = clock()\nfn clock() -> number = performanceNow()\nfn plain() -> number = 1\ncomponent App\n  state n = 0\n  derive later = earlier\n  derive earlier = wrapper()\n  resource feed = fetch({arg}) as shape number\n  view\n    text \"ok\"\n")).unwrap();
        emit(12,&Doc::file(&f),ca::resource_clock_warnings(&f));
    }
}

pub fn private_passes() {
    use super::{passes,hex};
    for body in ["let t = 1\n    n = n","copyText(n)\n    n = n","m = 1\n    if m == 2:\n      n = 2","n = n","n = 1\n    n = n","n = 2\n    n = doubled","if n == 2:\n      n = m","n = 1\n    if n == 2:\n      m = n","n = 1\n    copyText(n)","n = 0\n    send saved = keep(n)","n = 1\n    let v = n\n    m = v","n = 2\n    n = 3","n = 2\n    m = m"] {
        let f=parse(&format!("component App\n  state n = 1\n  state m = 0\n  derive doubled = n + n\n  action go\n    {body}\n  view\n    text n\n")).unwrap();
        let c=&f.components[0];
        for prior in [&[][..],&["other"],&["n"]] {
            let mut d=Doc::new();
            d.open(255,"",c.span);
            d.open(5,"",c.span);
            for name in prior {d.leaf(99,name,c.span)}
            for def in &c.derives {d.leaf(9,&def.name,c.span)}
            d.open(20,"",c.span);
            let stmts=&c.actions[0].body;
            d.stmts(stmts);
            d.close(); d.close(); d.close();
            let y=passes::later(&d,stmts,prior,&c.derives);
            println!("10:{}:{}",hex(&d.data),if y {"00"}else{""})
        }
    }
    for gate in ["performanceNow() > 0","n > 0","live > 0","clock() > 0","true"] {
        for body in ["n = 1","refresh feed","more feed","retry feed","send saved = store(n)","other()"] {
            let src=format!("fn clock() -> number = performanceNow()\ncomponent App\n  state n = 1\n  derive live = clock()\n  resource feed = fetch(n) as shape number\n  mutation saved as shape string then other\n  task tick when {gate}:\n    every(100, go)\n  action other\n    n = 2\n  action go\n    {body}\n  view\n    text n\n");
            let f=parse(&src).unwrap_or_else(|e|panic!("{src} {e:?}"));
            let base=parse("component App\n  view\n    text \"ok\"\n").unwrap();
            let types=contract_types::check(&base,|_|false).unwrap().types;
            let ck=contract_types::Checked{file:&f,types,expanded:expand(&f).unwrap()};
            let d=Doc::expanded(&f,&ck.expanded);
            for op in [2,4] {emit(op,&d,passes::diagnostics(op,&d,&ck))}
        }
    }
    for event in ["press=callback","scroll=callback","navigate=callback(1)","pointerdown=callback","input=callback","change=callback(1)"] {
        for also in [""," press=callback"," pan=callback"," keydown=callback"] {
            let src=format!("component App\n  state n = 1\n  action go\n    n = 2\n  view\n    Wrapper(cb=go)\ncomponent Wrapper\n  props\n    cb: action\n  view\n    Child(callback=cb)\ncomponent Child\n  props\n    callback: action\n  view\n    button \"a\" {event}\n    button \"b\"{also}\n");
            let f=parse(&src).unwrap();
            let base=parse(&src.replace(event,"press=callback").replace("navigate=callback(1)","press=callback")).unwrap();
            let types=contract_types::check(&base,|_|false).unwrap_or_else(|e|panic!("{src} {e:?}")).types;
            let ck=contract_types::Checked{file:&f,types,expanded:expand(&f).unwrap()};
            let d=Doc::checked(&ck);
            emit(6,&d,passes::diagnostics(6,&d,&ck))
        }
    }
}

pub fn breadth() {
    use super::hex;
    use std::collections::BTreeMap;
    for args in ["World()", "World(0)", "World(a=1)", "World(b=1, a=2)", "World(a=1, b=2, c=3)", "World(1,2)", "World(1,2,3)", "World(a=1, a=2)"] {
        let f=parse(&format!("component App\n  view\n    canvas surface={args}\n    canvas surface=Game(z=4)\n")).unwrap();
        for fields in [vec![], vec!["a".into(),"b".into()]] {
            let m=BTreeMap::from([("World".into(),fields),("Game".into(),vec!["x".into()])]);
            emit(9,&Doc::surfaces(&f,&m),ca::check_surface_arguments(&f,&m).err().unwrap_or_default());
        }
    }
    for term in ["feed","pending(feed)","pending(saved)","pending(other)","pending(1)","measure(n)","frame()","live()","later","liveArg(n)","n","n+n","pending(n)","n + feed","later + feed"] {
        let f=parse(&format!("fn live() -> number = performanceNow()\nfn liveArg(feed: number) -> number = feed\ncomponent App\n  state n = 0\n  derive later = live()\n  derive test = {term}\n  derive outer = test + test\n  resource feed = fetch(n) as shape number\n  mutation saved as shape string\n  view\n    text n\n")).unwrap();
        let e=expand(&f).unwrap();
        let span=e.root.span;
        let mut lines=vec![];
        for name in ["outer","test","saved"] {
            lines.push(PropertyLine{span,form:PropertyForm::Hold{name:name.into(),test:PropertyTest::Whole}});
        }
        lines.push(PropertyLine{span,form:PropertyForm::OnlyWrites(vec!["saved".into(),"n".into()])});
        let ps=[PropertyDecl{name:"read".into(),kind:PropertyKind::Always,span,lines}];
        let mut d=Doc::expanded(&f,&e);
        d.add_properties(&ps);
        emit(11,&d,ca::check_properties(&e.root,&f.fns,&ps));
    }
    let mut inputs=vec![];
    for depth in [1,2,6,7,8,9,10] {
        let mut src=String::from("component App\n  view\n    Box0(keys=\"Meta+j\")\n    Box0(keys=\"Alt+Tab\")\n");
        for i in 0..depth {
            src.push_str(&format!("component Box{i}\n  props\n    keys: string\n  view\n    "));
            if i+1==depth {src.push_str("button \"go\" aria-keyshortcuts=keys\n")}else{src.push_str(&format!("Box{}(keys=keys)\n",i+1))}
        }
        inputs.push(src);
    }
    for v in ["\"j\"","\"Meta+notakey\"","\"Alt+Control+Escape\"","keys","(flag ? keys : \"Alt+F4\")","(flag ? \"Control+j\" : \"Meta+j\")","\"Meta+j Meta+j Alt+F4\"","\"Meta+Shift+J Shift+Meta+J Ctrl+J\"","\"Control++ Control+8 Control+* Control+PageUp\"","\"Control+J\\u{3000}Meta+Tab\"","\"  \"","\"Alt+Escape Control+Escape Control+Shift+Escape Alt+Space Alt+Tab Control+Alt+Delete\""] {
        inputs.push(format!("component App\n  state flag = true\n  state keys = \"Meta+j\"\n  view\n    button \"go\" aria-keyshortcuts={v}\n    button \"again\" aria-keyshortcuts={v}\n"));
    }
    for src in inputs {
        let f=parse(&src).unwrap_or_else(|e|panic!("{src} {e:?}"));
        let d=Doc::file(&f);
        println!("14:{}:{:02x}",hex(&d.data),ca::declares_shortcuts(&f) as u8);
        emit(15,&d,ca::check_windows_shortcuts(&f));
        for worlds in [BTreeMap::new(),BTreeMap::from([("Game".into(),BTreeMap::from([("KeyJ".into(),vec!["fire".into(),"move".into()]),("NumpadAdd".into(),vec!["add".into()])])),("Other".into(),BTreeMap::from([("KeyJ".into(),vec!["jump".into()])]))])] {
            emit(16,&Doc::world(&f,&worlds),ca::check_shortcut_keys(&f,&worlds))
        }
    }
}

pub fn guard_cases() {
    use super::passes;
    for key in ["n","m","n+m","pending(saved)","hasMore(feed)","feed","live","clock()","1"] {
        for body in ["n = 1","more feed","retry feed","refresh feed","send saved = store(m)","other()"] {
            let src=format!("fn clock() -> number = performanceNow()\ncomponent App\n  state n = 1\n  state m = 2\n  derive live = n + m\n  resource feed = fetch(n) as shape number\n  mutation saved as shape string then other\n  task tick key={key}:\n    change(go)\n  task next key=m:\n    change(other)\n  action other\n    n = 2\n  action go\n    {body}\n  view\n    text n\n");
            let f=parse(&src).unwrap();
            let base=parse("component App\n  view\n    text \"ok\"\n").unwrap();
            let types=contract_types::check(&base,|_|false).unwrap().types;
            let ck=contract_types::Checked{file:&f,types,expanded:expand(&f).unwrap()};
            let d=Doc::expanded(&f,&ck.expanded);
            emit(2,&d,passes::diagnostics(2,&d,&ck))
        }
    }
    for a in ["1 == n","n == 1 || n == 2","n == 1 || m == 1","n == m","n == 1 || n == 3"] {
        for b in ["n == 1 || n == 2","n == 3 || n == 4","m == 1","2 == n"] {
            let src=format!("component App\n  state n = 1\n  state m = 2\n  mutation saved as shape string\n  action go\n    if {a}:\n      send saved = store(n)\n    if {b}:\n      send saved = store(n)\n  view\n    text n\n");
            let f=parse(&src).unwrap();
            let ck=contract_types::check(&f,|_|false).unwrap();
            let d=Doc::expanded(&f,&ck.expanded);
            emit(4,&d,passes::diagnostics(4,&d,&ck))
        }
    }
    for expr in ["n + n","d + d","nested + d","n == 1 ? d : n","pending(saved)","n == 1 ? n : m","n == 1 && d == 2"] {
        for target in ["n = 2","send saved = store(n)","m = 1"] {
            let src=format!("component App\n  state n = 1\n  state m = 2\n  derive d = n + 1\n  derive nested = d + d\n  mutation saved as shape string\n  action go\n    {target}\n    let tmp = {expr}\n    m = 1\n  view\n    text n\n");
            let f=parse(&src).unwrap();
            let ck=contract_types::check(&f,|_|false).unwrap();
            emit(3,&Doc::expanded(&f,&ck.expanded),ca::read_after_assign(&ck));
        }
    }
    for tag in ["button","iframe","select","input","textarea markup=\"markdown\""] {
        for binding in ["userpromptopened=go","resize=1","capture=true","select=go","scroll=go","input=go","press=go(missing)","press=go(n.length)"]{
            handler_case(&format!("component App\n  state n = 1\n  action go(x: string, y: string)\n    n = 2\n  view\n    {tag} {binding}\n"));
        }
    }
    for command in ["share","haptic","playSound","saveFile","requestMIDIAccess","openWindow","copyText","openURL"] {
        for caps in ["clipboard","midi, files, audio, haptics, share, window"] {
            let src=format!("app App uses [{caps}]\ncomponent App\n  state n = 1\n  action go\n    n = 2\n  view\n    text n\n");
            let mut f=parse(&src).unwrap();
            let ck=contract_types::check(&f,|_|false).unwrap();
            let (types,mut expanded)=(ck.types,ck.expanded);
            let c=&mut f.components[0];
            c.actions[0].body.push(Stmt::Command{name:command.into(),args:vec![],span:c.span});
            expanded.root=c.clone();
            let ck=contract_types::Checked{file:&f,types,expanded};
            emit(7,&Doc::checked(&ck),ca::check_all(&ck).err().unwrap_or_default());
        }
    }
}

pub fn additions() {
    for params in ["x: string, y: option<string>","x: string, y: string","x: number, y: option<string>","x: number, y: number"] {
        for event in ["reorderdrop","pan"]{
            handler_case(&format!("component App\n  state n = 1\n  action go({params})\n    n = 2\n  view\n    button \"go\" {event}=go\n"));
        }
    }
    for tag in ["button","canvas","input"] {
        for attr in ["surface=World(1)","surface=foo","other=World(1)","surface=\"test\" other=World(1)"]{
            let f=parse(&format!("component App\n  view\n    {tag} {attr}\n")).unwrap();
            let m=std::collections::BTreeMap::new();
            emit(9,&Doc::surfaces(&f,&m),ca::check_surface_arguments(&f,&m).err().unwrap_or_default())
        }
    }
    for body in ["send saved = keep(count)\n    saved = none\n    send saved = keep(count)","count = 1\n    count = 2","send saved = keep(count)\n    saved = none\n    saved = none","if count == 1:\n      saved = none\n    else:\n      send saved = keep(count)\n    saved = none"] {
        let src=format!("component App\n  mutation saved as shape string\n  state count = 0\n  action other\n    send saved = keep(count)\n    saved = none\n  action go\n    {body}\n  view\n    text count\n");
        let f=parse(&src).unwrap();
        let ck=contract_types::check(&f,|_|false).unwrap();
        let d=Doc::expanded(&f,&ck.expanded);
        emit(4,&d,super::passes::diagnostics(4,&d,&ck));
        emit(5,&d,ca::send_assigned(&ck));
    }
    for key in ["n", "clock() + performanceNow()", "both"]{
        let f=parse(&format!("fn clock() -> number = 2\ncomponent App\n  state n = 1\n  derive both = clock() + performanceNow()\n  task tick when {key} > 0:\n    every(100, go)\n  action go\n    n = 2\n  view\n    text n\n")).unwrap();
        let ck=contract_types::check(&f,|_|false).unwrap();
        let d=Doc::expanded(&f,&ck.expanded);
        emit(2,&d,super::passes::diagnostics(2,&d,&ck))
    }
    for extra in ["","component Child\n  view\n    text \"a\"\n"] {
        checked(&format!("component App\n  props\n    title: string\n  view\n    text title\n{extra}"));
    }
}

pub fn custom_tags(){
    let mut f=parse("component App\n  view\n    button \"ok\" press=missing\n").unwrap();
    let base=parse("component App\n  view\n    text \"ok\"\n").unwrap();
    for name in ["button","custom-x","-item","thing-abc","widget-panel"] {
        let ck=contract_types::check(&base,|_|false).unwrap();
        let (types,mut expanded)=(ck.types,ck.expanded);
        if let Node::Element{tag,..}=&mut f.components[0].view[0]{*tag=name.into()}
        expanded.root=f.components[0].clone();
        both(&contract_types::Checked{file:&f,types,expanded});
    }
}

pub fn composite() {
    let src="app App uses [clipboard]\nroutes nav\n  home \"/\"\ncomponent App\n  state n = 0\n  resource events = exactMIDI() as shape number\n  action go\n    n = 2\n  view\n    button \"submit\" midimessage=go\n";
    let f=parse(src).unwrap();
    let checked=parse("app App uses [routes]\nroutes nav\n  home \"/\"\ncomponent App\n  state n = 0\n  resource events = fetch() as shape number\n  action go\n    n = 2\n  view\n    text n\n").unwrap();
    for k in 0..3 {
        let mut f=f.clone();
        let c=&mut f.components[0];
        let at=c.span;
        if k==1 {c.tasks.push(Task{name:"start".into(),kind:TaskKind::After,gate:None,key:None,timer:(Expr::Number(42.,at),"go".into(),at),options:vec![],span:at})}
        if k==2 {c.sequences.push(Sequence{name:"finish".into(),gate:None,key:None,tracks:Expr::List(vec![],at),options:vec![],ended:Some(("go".into(),at)),span:at})}
        let types=contract_types::check(&checked,|_|false).unwrap().types;
        let ck=contract_types::Checked{file:&f,types,expanded:expand(&f).unwrap()};
        both(&ck);
        super::footprints::table(&f,&ck.expanded);
    }
    for src in [
        "component App\n  state n = 1\n  view\n    text n\ncomponent Child\n  state m = 2\n  action respond\n    m = 3\n  view\n    button \"go\" press=respond\n",
        "component App\n  state n = 1\n  view\n    text n\ncomponent Child\n  props\n    a: string\n  action go\n    copyText(a)\n  view\n    button \"go\" press=go(a)\n",
        "component App\n  resource feed = fetch(1) as shape number\n  action go\n    copyText(\"x\")\n  view\n    button \"go\" press=go(feed)\n",
        "component App\n  state n = 1\n  mutation saved as shape string then first\n  task run when true:\n    every(50, second)\n  action first\n    n = 2\n  action second\n    n = 3\n  view\n    text n\n",
    ]{
        let f=parse(src).unwrap();
        let ck=contract_types::check(&f,|_|false).unwrap_or_else(|e|panic!("{src} {e:?}"));
        both(&ck);
        super::footprints::table(&f,&ck.expanded);
    }
}
