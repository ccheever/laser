from pathlib import Path
import re

local = Path("export/oracle")


def prepare(c, stock):
    pass


def projection():
    codec=Path("check/oracle/design.rs").read_text().split("pub(crate) fn design(")[0]
    return (local/"adapter/branches.rs").read_text().replace("// design codec",codec)


def instrument(c, dst, example):
    # Keep the private oracle bodies intact in a separate example crate.
    root = dst.parents[1]
    inputs = set()
    for stem in ("export", "export_dials", "scale"):
        text = (root / f"tests/it/{stem}.rs").read_text()
        inputs.update(re.findall(r'"([^"\\\n]*(?:light|dark))"', text))
    c.write(dst/"contexts.rs", "&["+ ",".join('"'+s+'"' for s in sorted(inputs))+"]")
    path = dst/"export.rs"
    c.write(path,path.read_text()+'\npub(crate) use refs::{named as sample_named, context_map as sample_map, tokens_by_context as sample_tokens};\n')
    codec=projection().split("pub(crate) fn contexts(")[0].replace("mod projection", "pub(crate) mod projection").replace("pub(super)", "pub(crate)")
    c.write(path,path.read_text().replace("fn sides_of(","pub(crate) fn sides_of(")+codec)
    c.write(path,path.read_text()+'\npub(crate) use reimport::baseline_for as sample_baseline;\n')
    path=dst/"export/reimport.rs"
    c.write(path,path.read_text().replace('fn baseline_for(', 'pub(crate) fn baseline_for('))
    path=dst/"export_dials.rs"
    c.write(path,path.read_text().replace("fn sides(","pub(crate) fn sides(").replace("fn label(","pub(crate) fn label("))
    c.write(path,path.read_text().replace("fn names(","pub(crate) fn names(").replace("fn same(","pub(crate) fn same("))
    path=dst/"export_kinds.rs"
    c.write(path,re.sub(r"(?m)^fn (keyword_curve|bezier|members)\(", r"pub(crate) fn \1(",path.read_text()))
    example=example.replace("// colour codec",Path("color/oracle/colorpack.rs").read_text().split("fn chalf")[0])
    path = dst/"export/refs.rs"
    c.write(path,path.read_text().replace("pub(super) fn ","pub(crate) fn "))
    wire=Path("themes/oracle/json.rs").read_text()
    return example.replace("// wire",wire[wire.index("fn json_wire"):wire.index("fn json_answer")])


def bypass(c,src,group):
    a=group/"oracle/adapter"
    wire=Path("themes/oracle/json.rs").read_text()
    code=(a/"refs.rs").read_text().replace("// wire",wire[wire.index("fn json_wire"):wire.index("fn json_answer")])
    c.write(src/"export/refs.rs",code)
    p=src/"export.rs"
    s=p.read_text()
    s=s[:s.index("pub fn is_own(")]+(a/"metadata.rs").read_text()+s[s.index("/// A colour object as Forma writes it"):]
    s=s[:s.index("pub(crate) fn contexts(")]+projection()+s[s.index("fn side("):s.index("pub(crate) fn branch(")]
    c.write(p,s.replace("mod refs;","pub(crate) mod refs;"))
    p=src/"export_dials.rs"
    s=p.read_text()
    s=s[:s.index("fn sides(")]+'fn sides(text:&str)->[String;2]{crate::export::split_sides(text,true).unwrap()}\n'+s[s.index("fn names("):]
    c.write(p,s[:s.index("fn label(")]+'use crate::export::label;\n'+s[s.index("fn css("):])
    s=p.read_text()
    pack=Path("color/oracle/colorpack.rs").read_text().split("fn chalf")[0]
    read=Path("color/oracle/adapter/fold.rs").read_text().split("    fn half(")[0]+"}\n"
    code=(a/"dials.rs").read_text().replace("// wide codec",pack+read)
    s=s[:s.index("fn same(")]+code+s[s.index("pub(crate) fn candidate("):]
    c.write(p,s[:s.index("fn names(text: &str")]+s[s.index("fn modes_of("):])
    p=src/"export_kinds.rs"
    s=p.read_text()
    s=s[:s.index("fn keyword_curve(")]+(a/"kinds.rs").read_text()+s[s.index("fn family_json("):]
    s=s.replace("keyword_curve(e).or_else(|| bezier(e))","curve(e)")
    start=s.index("pub(crate) fn alike(a: &Json")
    c.write(p,s[:start]+s[s.index("fn canonical(",start):])
    p=src/"export/reimport.rs"
    s=p.read_text().replace('header(incoming).and_then','header(incoming).as_ref().and_then').replace('let axes = header(&base)','let axes = header(&base).as_ref()')
    s=s[:s.index("fn baseline_for(")]+(a/"baseline.rs").read_text()+s[s.index("/// Re-import a Forma export"):]
    c.write(p,s)
    return ["export/refs.rs","export.rs (metadata, contexts, branch, sides)", "export_dials.rs (names, sides, label and CSS comparison)", "export_kinds.rs (curves, members and JSON comparison)", "export/reimport.rs (baseline_for)"]
