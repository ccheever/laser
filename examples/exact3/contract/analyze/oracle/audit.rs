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
