from pathlib import Path as P
import os,re,runpy
here=P(__file__).resolve().parent
src=P(os.environ["RUST_TREE"])/"contract/syntax/src"
runpy.run_path(str(here/"adapter/codec.py"))
codec=P("su_codec.rs").read_text().replace('self.expression.map_or(0, |n| n.get())','0')
codec=codec.replace('s.expression = std::num::NonZeroU32::new(narrow(a[4]));','')
P("external.rs").write_text(codec)
inline=(src/"inline/tests.rs").read_text()
cases=(src/"share.rs").read_text().split("fn distinct_calls_need_only_one_pass()")[1]
strings=re.findall(r'"(\[f\(1\).*?\]|[^"]*f\(x\)[^"]*)"',cases)
assert len(strings)==11,strings
P("inputs.rs").write_text(inline[inline.index("struct Rng"):inline.index("#[derive",inline.index("struct Rng"))]+
    re.search(r"const NAMES:.*",inline)[0]+"\nconst CALLS:&[&str]=&"+repr(strings).replace("'",'"')+";\n")
P("vectors.rs").write_bytes((here/"vectors.rs").read_bytes())
