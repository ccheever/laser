"""Install only in the scratch workspace. Preserve stock Rust types and tests."""
from pathlib import Path
import ast, json, os, re, shutil

tree = Path(os.environ["RUST_TREE"])
here = Path.cwd()
assert here.is_relative_to(Path(os.environ["TMPDIR"]).resolve())
stock = tree/"contract/syntax"
dest = here/"work/contract/syntax"
adapter = Path(__file__).parent
shutil.copytree(stock, dest, dirs_exist_ok=True)
src = dest/"src"
for name,marker in [("lexer", "enum Delim {"), ("lex_raw", "impl RawToken {")]:
    f=src/(name+".rs")
    code=f.read_text().split(marker)[0]
    if name=="lexer":
        code=code.rsplit("#[derive",1)[0].replace("use crate::lex_raw::{scan_raw, split_unit_number, RawKind, RawToken};","use crate::lex_raw::RawToken;")
    code=re.sub(r'^use crate::(grammar_table|lexer)::.*;\n','',code,flags=re.M)
    f.write_text(code+(adapter/f.name).read_text())

# Rust consumers require static references. Materialize K ROM verbatim.
lex=adapter.parents[1]/"lex"
def table(name):
    file="rows" if name=="LEX_IDS" else "grammar_table"
    data=(lex/(file+".lsrk")).read_text()
    encoded=re.search(r"^const CS_"+name+r": Slice\[u8\]=(.*)$",data,re.M)[1]
    words=ast.literal_eval(encoded).decode().split("\0")
    assert words.pop()==""
    return "/// K vocabulary in declaration order.\npub const "+name+": &[&str] = &"+json.dumps(words)+";\n"

names="KEYWORDS TOP_LEVEL_KEYWORDS KNOWN_UNITS OPERATORS CONTINUATION_OPERATORS STATE_PSEUDOS PART_PSEUDOS LEX_IDS"
(src/"grammar_table.rs").write_text("//! Contract grammar vocabulary from K.\n"+"".join(map(table,names.split()))+(adapter/"grammar_table.rs").read_text())
p=src/"lib.rs"
code=p.read_text()
a=code.index("pub const HOST_COMMANDS")
b=code.index("];",a)+2
p.write_text(code[:a]+table("HOST_COMMANDS")+code[b:])
code=p.read_text()
a=code.index("    pub(crate) fn token(self) -> Self {")
b=code.index("/// The commands a host answers",a)
c=code.index("impl std::fmt::Display for TypeExpr",b)
assert code[c:].count("pub fn ")==1
shutil.copyfile(adapter/"type_rows.rs",src/"type_rows.rs")
p.write_text(code[:a]+(adapter/"lib_impl.rs").read_text()+"\n"+code[b:c]+(adapter/"type_impl.rs").read_text())
