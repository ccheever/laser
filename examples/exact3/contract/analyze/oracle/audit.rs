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
