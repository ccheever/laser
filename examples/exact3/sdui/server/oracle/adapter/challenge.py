"""Change inputs *inside* the native bindings on demand in the differential binary.

The caller and the Rust reference still see the original input. K must supply
the answer to the second input, even if the adapter also has access to Rust.
"""
from pathlib import Path
import re

# Each substitution has a pair of witnesses in controls.rs. Keep the URL
# production flag false on both sides to exercise the audit's selective fault.
edits={
    "validate_first_party_url": 'let url = if challenge() { b"https://userXh/" as &[u8] } else { url };',
    "parse_formula": "if challenge() { b[0]=b'2'; }",
    "parse_query": 'let target = if challenge() { b"/?a=2" as &[u8] } else { target };',
    "request_host_name": "let present = present && !challenge();",
    "parse_tex_to_math_ast": 'let s = if challenge() { b"2" as &[u8] } else { s };',
    "compile_tex_to_wire": 'let s = if challenge() { b"2" as &[u8] } else { s };',
    "lower_math_rules_to_vector": 'let s = if challenge() { &[0u8,0,0,64,0,0,128,63] as &[u8] } else { s };',
    "layout_diagram": 'let n = if challenge() { 65 } else { n };',
}

def instrument(code,base,abi):
    diagram=(base/"diagram.rs").read_text()
    layout=diagram[diagram.index("pub fn layout_diagram"):]
    (abi/"layout.rs").write_text(layout)
    entries=[]
    for module in ("sdk","math","expr_parser","example","diagram"):
        source=layout if module=="diagram" else (base/(module+".rs")).read_text()
        prefix="" if module=="example" else "pub "
        entries.extend(re.findall("^"+prefix+r"fn (\w+)\(",source,re.M))
    assert sorted(entries)==sorted([*edits,"parse_interp"]), entries
    (abi/"entries.txt").write_text("".join(e+"\n" for e in sorted(entries)))
    for name,edit in edits.items():
        pattern=r'(?m)^(pub fn ss_'+name+r'\(.*\{)$'
        code,n=re.subn(pattern,lambda m:m[1]+"\n    "+edit,code)
        assert n==1,name
    return code.replace("pub mod ffi {","""pub mod ffi {
std::thread_local! {
    static CHALLENGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static LAST: std::cell::Cell<(&'static str,usize)> = const { std::cell::Cell::new(("",0)) };
}
pub fn set_challenge(on:bool) { CHALLENGE.set(on); }
fn challenge()->bool { CHALLENGE.get() }
pub fn last_call()->(&'static str,usize) { LAST.get() }
""")
