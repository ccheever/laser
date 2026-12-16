"""Instrument only a copy of the fixture calls. The rlib comes from the untouched workspace."""
from pathlib import Path
import json, os, re, subprocess
r=Path(os.environ["RUST_TREE"])/"contract/syntax"
here=Path(__file__).resolve().parent
libs=[Path(p) for l in open("stock.json") for p in json.loads(l).get("filenames",[]) if p.endswith(".rlib")]
lib,=[p for p in libs if p.name.startswith("libcontract_syntax")]
deps=["-Ldependency="+str(p) for p in sorted({l.parent for l in libs})]
Path("stock.args").write_text("\n".join(deps+["--extern","contract_syntax="+str(lib)])+"\n")
tests=(r/"tests/it/fmt.rs").read_text()
names=re.findall(r"#\[test\]\nfn (\w+)\(",tests)
tests=tests.replace("#[test]","").replace("//!","//")
for fun in ["format","format_canonical","parse","Lexer::tokenize"]:
    tests=re.sub(r'(?<!\w)(?:contract_syntax::)?'+fun+r'\(', 'crate::observe_'+fun.split(':')[-1]+'(', tests)
Path("fixture_body.rs").write_text(tests+"\npub fn collect(){\n"+"".join(f'case("{n}"); {n}();\n' for n in names)+"}\n")
lex=(r/"src/lexer.rs").read_text()
raw=(r/"src/lex_raw.rs").read_text()
slate=(r/"src/fmt_slate.rs").read_text()
origin=(r/"src/fmt_slate/origin.rs").read_text()
Path("private.rs").write_text('mod lexer {\n'+lex[lex.index("pub(crate) fn template_literal_end"):]+'}\nmod lex_raw {pub use contract_syntax::lex_raw::*;\n'+raw[raw.index("pub(crate) fn vendor_attr_dashes"):raw.index("fn scan_ident_tail")]+'}\nuse lex_raw::{scan_raw,RawKind,RawToken}; use lexer::template_expr_end;\n'+slate[slate.index("pub(crate) fn rewrite_legacy"):]+'\nmod origin {\n'+origin+'}\n')
Path("slate.txt").write_text((here/"slate.txt").read_text())
Path("main.rs").write_text((here/"harvest.rs").read_text())
subprocess.run(["rustc","--edition=2024","-O","-Cpanic=abort","main.rs","@stock.args","-o","harvest"],check=True)
with open("vectors.tsv","w") as f:subprocess.run(["./harvest"],stdout=f,check=True)
