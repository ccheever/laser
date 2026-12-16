"""Change only the second K return. A probe alone must never satisfy the test."""


def inject(code, linked=False):
    start=code.index("pub fn te_collapse_normal(")
    end=code.index("Ok(out_ret)",start)
    assert "LaserError::from_status(st)?;" in code[start:end]
    choose='std::env::var_os("TE_TEST_DIRTY").is_some()' if linked else 'crate::selected(10001)'
    short="" if linked else "if crate::selected(10002) { out_ret-=1; }"
    return code[:end]+f'''if text==b"a  b" && out_ret==3 && dst.starts_with(b"a b") {{
        if {choose} {{ dst[0]=b'X'; }}
        {short}
    }}
    '''+code[end:]


def bypass(q,opts):
    # Compile both a probe-only fallback and a fallback which even performs
    # the second call but discards its output. Both compute the right answer.
    import stage
    original=stage.whitespace()
    a=original.index("        -2 => {")
    b=original.index("        e => panic!",a)
    prefix="""extern crate alloc;
use exact_layout::WhiteSpace;
use exact_text::whitespace::{self as stock, Trailing};
"""
    suffix="""
fn main() {
    let result=collapse_normal("a  b");
    println!("{result}");
}
"""
    outcomes={}
    for name,body in (
        ("probe","        -2 => stock::collapse_normal(text),\n"),
        ("discard",original[a:b].replace("Cow::Owned(String::from_utf8(dst).unwrap())",
                                         "stock::collapse_normal(text)"))):
        (q.scratch/"bypass.rs").write_text(prefix+original[:a]+body+original[b:]+suffix)
        q.run(*opts,"bypass.rs","-o","bypass")
        assert q.run("./bypass",0,0).strip()=="a b"
        out=q.run("./bypass",0,10001).splitlines()
        assert out==(["injected 10001"] if name=="discard" else [])+["a b"],out
        outcomes[name]=out
    return outcomes
