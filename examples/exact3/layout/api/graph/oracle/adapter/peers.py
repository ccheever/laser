"""Install peer bindings into the same disposable workspace and Rust crate."""
from pathlib import Path
import ast
from workspace import method

API=Path(__file__).resolve().parents[3]

def install(src):
    lists=API/"lists/oracle"
    folder=lists/"adapter"
    (src/"list_wire.rs").write_bytes((lists/"wire.rs").read_bytes())
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod list_wire;\n")
    for module,adapter,start,mid,end in [
        ("space","space","#[derive(Clone, Copy, Debug, Default, Eq)]","impl ConstraintSpace","/// Values by id"),
        ("lanes","lane_view","/// Stride","/// Persistent chunked","pub(crate) trait LanesTable"),
    ]:
        path=src/(module+".rs")
        stock=path.read_text()
        at=(stock.index("#[derive",stock.index("impl Hash for ConstraintSpace"))
            if module=="space" else stock.index("/// Sparse checkpoint"))
        values=stock[stock.index(start):stock.index(mid)]+stock[at:stock.index(end)]
        path.write_text((folder/(adapter+".rs")).read_text().replace("// VALUES",values))
    (src/"child_list.rs").write_bytes((folder/"child_list.rs").read_bytes())
    # Reuse the text group's installer without importing its separate CLI.
    text=API/"text"
    files=text/"oracle/adapter"
    path=files/"integrate.py"
    tree=ast.parse(path.read_text())
    tree.body=[d for d in tree.body if isinstance(d,ast.FunctionDef) and d.name=="install_lines"]
    env=dict(method=method,FILES=files,HERE=text)
    exec(compile(tree,str(path),"exec"),env)
    env["install_lines"](src)
    for name in ("lanes","space","child_list","lines"):
        path=src/(name+".rs")
        path.write_text(path.read_text().replace("use lists_k::*;", "use graph_k::*;")
                        .replace("use text_k as k;", "use graph_k as k;"))
