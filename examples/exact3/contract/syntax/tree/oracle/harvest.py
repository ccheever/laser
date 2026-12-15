"""Log method arguments in a disposable copy. The oracle links stock Rust."""
import os, shutil
from pathlib import Path
src = Path(os.environ["RUST_TREE"])

root = Path("work/contract/syntax/src")
with (root/"lib.rs").open("a") as out:
    out.write(r'''
fn tree_capture(code: &str, a: &str, b: &str) {
    use std::io::Write;
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap();
    let mut f = std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var("CS_CAPTURE").unwrap()).unwrap();
    let hex = |s: &str| s.bytes().map(|x| format!("{x:02x}")).collect::<String>();
    writeln!(f, "{} {} {}", code, hex(a), hex(b)).unwrap();
}
''')
for path, name, args in [
    ("state", "state_of", 'attr, ""'),
    ("state", "state_attr", "state, property"),
    ("part", "part_attr", "part, property"),
]:
    file = root/(path+".rs")
    code = file.read_text()
    i = code.index("{", code.index("fn "+name+"("))+1
    file.write_text(code[:i]+f'\n    crate::tree_capture("{name}", {args});'+code[i:])

# Capture normalized method arguments where only part of an AST is observed.
def capture(module,method,statement):
    path=root/(module+".rs")
    code=path.read_text()
    start=code.index("{",code.index("fn "+method+"("))+1
    path.write_text(code[:start]+"\n"+statement+"\n"+code[start:])
for name in ("is_input_switch","is_input_multiple","is_scroll_document"):
    capture("ast/controls",name,f'''
    match positional {{
        Expr::Ident(s,_)=>crate::tree_capture("{name}",tag,s),
        _=>crate::tree_capture("{name}_other",tag,""),
    }}''')
capture("ast/controls","edits_text",'crate::tree_capture("edits_text",control.unwrap_or(""),"");')
capture("ast/vnext","from_name",'crate::tree_capture("outcome",name,"");')
capture("ast/collections","forms",'''
    crate::tree_capture("forms",&format!("{}{}{}{}",self.second_key.is_some() as u8,
        self.order_served as u8,(!self.field_paths.is_empty()) as u8,self.partition.is_some() as u8),"");''')
# The extent table and occurrence handle are crate-private. Preserve the
# Rust method body and capture its actual answer alongside those inputs.
p=root/"ast.rs"
s=p.read_text()
a=s.index("{",s.index("pub fn expression("))+1
b=s.index("\n    }",a)
p.write_text(s[:a]+"""
        let answer=(|| {"""+s[a:b]+"""
        })();
        let id=expr.site().source_id;
        let length=self.expressions.0.get(&id).map_or(0,Vec::len);
        let occurrence=expr.expression_id().map_or(0,NonZeroU32::get);
        crate::tree_capture("extent",&format!("{id},{length},{occurrence}"),
            if answer.is_some() {"1"} else {"0"});
        answer"""+s[b:])
