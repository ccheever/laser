from pathlib import Path
import re

local = Path("export/oracle")


def prepare(c, stock):
    pass


def projection():
    codec=Path("check/oracle/design.rs").read_text().split("pub(crate) fn design(")[0]
    return (local/"adapter/branches.rs").read_text().replace("// design codec",codec)


def instrument(c, dst, example):
    import importlib.util
    spec=importlib.util.spec_from_file_location("batch_trace",local/"trace.py")
    tracer=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tracer)
    example=tracer.instrument(c,dst,example)
    # Keep the private oracle bodies intact in a separate example crate.
    root = dst.parents[1]
    tracer.tokens(c,dst/"export.rs")
    tracer.decisions(c,dst)
    inputs = set()
    for stem in ("export", "export_dials", "scale"):
        text = (root / f"tests/it/{stem}.rs").read_text()
        inputs.update(re.findall(r'"([^"\\\n]*(?:light|dark))"', text))
    c.write(dst/"contexts.rs", "&["+ ",".join('"'+s+'"' for s in sorted(inputs))+"]")
    path = dst/"export.rs"
    c.write(path,path.read_text()+'\npub(crate) use refs::{named as sample_named, context_map as sample_map, tokens_by_context as sample_tokens};\n')
    codec=projection().split("pub(crate) fn contexts(")[0].replace("mod projection", "pub(crate) mod projection").replace("pub(super)", "pub(crate)")
    c.write(path,path.read_text().replace("fn rendered(","pub(crate) fn rendered(").replace("fn colour_json(", "pub(crate) fn colour_json(").replace("fn reads_as(", "pub(crate) fn reads_as(").replace("fn insert(", "pub(crate) fn insert(").replace("fn sides_of(","pub(crate) fn sides_of(")+codec)
    c.write(path,path.read_text()+'\npub(crate) use reimport::baseline_for as sample_baseline;\n')
    c.write(path,path.read_text()+(local/"adapter/document.rs").read_text())
    path=dst/"export/reimport.rs"
    c.write(path,path.read_text().replace('fn baseline_for(', 'pub(crate) fn baseline_for('))
    path=dst/"export_dials.rs"
    c.write(path,path.read_text().replace("fn sides(","pub(crate) fn sides(").replace("fn label(","pub(crate) fn label("))
    c.write(path,path.read_text().replace("fn names(","pub(crate) fn names(").replace("fn same(","pub(crate) fn same("))
    c.write(path,path.read_text().replace("fn modes_of(","pub(crate) fn modes_of(")+(local/"group_probe.rs").read_text())
    design=(root/"tests/it/export_dials.rs").read_text().split("const DESIGN: &str = ",1)[1].split('";',1)[0]+'"'
    c.write(dst/"dial_design.rs",design)
    tests=(root/"tests/it/export.rs").read_text()
    c.write(dst/"all_kinds.rs",tests.split("const KINDS: &str = ",1)[1].split(";\n",1)[0])
    common=(root/"tests/it/common.rs").read_text().replace("use exact_forma::","use crate::")
    c.write(dst/"common.rs",common)
    example=example.replace("mod samples {","mod common;\nmod samples {")
    path=dst/"export_kinds.rs"
    c.write(path,re.sub(r"(?m)^fn (keyword_curve|bezier|members)\(", r"pub(crate) fn \1(",path.read_text()))
    c.write(path,path.read_text()+(local/"adapter/read.rs").read_text().split("// entry")[0])
    example=example.replace("// colour codec",Path("color/oracle/colorpack.rs").read_text().split("fn cfold")[0])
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
    s=s[:s.index("pub(crate) fn contexts(")]+projection()+s[s.index("fn side("):s.index("/// The line of token")]
    half=Path("color/oracle/colorpack.rs").read_text().split("fn cfold")[0]
    half+=Path("color/oracle/adapter/fold.rs").read_text().split("    fn half(")[0]+"}\n"
    s=s[:s.index("/// Within a space")]+(a/"colour.rs").read_text().replace("// half codec",half)+s[s.index("/// Put `token`"):]
    s=s[:s.index("/// Put `token`")]+(a/"tree.rs").read_text()+s[s.index("/// The export of a checked design"):]
    s=s[:s.index("    // A name another one")]+s[s.index("    let mut errors = Vec::new();"):]
    s=s[:s.index("        let mut tree = Map::new();")]+(a/"token.rs").read_text()+s[s.index("    if !errors.is_empty() {"):]
    s=s[:s.index("    let digest = serde_json::from_str")]+"""
    let ir=crate::import::read_json(&f.ir(),false);
    let ir=if ir[..4]==[0;4]{crate::import::json_at(&ir,&mut 4)}else{Value::Null};
    let input=refs::tape(&doc_packet(f,&contexts,ir,map));
    let tape=refs::receive(|dst|laser_forma::forma_export_dtcg(&input,dst).unwrap());
    let mut frames=vec![0;tape.len()/8];
    let out=refs::receive(|dst|laser_forma::forma_export_pretty(&tape,&mut frames,dst).unwrap());
    Ok(String::from_utf8(out).unwrap())
}
"""+(a/"document.rs").read_text()+s[s.index("/// Whether `text` is a Forma"):]
    s=s[:s.index("/// What the export says")]+s[s.index("/// One context:"):]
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
    s=p.read_text()
    codec=Path("check/oracle/design.rs").read_text().split("pub(crate) fn design(")[0]+(a/"dial_packet.rs").read_text()
    offer=(a/"offers.rs").read_text().replace("// codec",codec)
    text=s[:s.index("pub(crate) fn candidate(")]+offer+s[s.index("pub(crate) struct Dialed"):s.index("pub(crate) fn dials(")]
    text+=(a/"group.rs").read_text()+(a/"marks.rs").read_text()
    text+="fn impacts(cur:&Folding,current:&str,changes:&mut [DialChange],vocab:&Vocab){\n"+s[s.index("    let fold = |ops:"):s.index("    pins\n}",s.index("    let fold = |ops:"))]+"}\n"
    c.write(p,text+s[s.index("use crate::export::label;"):])
    p=src/"export_kinds.rs"
    s=p.read_text()
    s=s[:s.index("fn keyword_curve(")]+(a/"kinds.rs").read_text()+s[s.index("fn family_json("):]
    s=s.replace("keyword_curve(e).or_else(|| bezier(e))","curve(e)")
    s=s[:s.index("fn read_dimension(")]+(a/"read.rs").read_text()+s[s.index("type Modes ="):]
    start=s.index("pub(crate) fn alike(a: &Json")
    c.write(p,s[:start]+s[s.index("fn canonical(",start):])
    p=src/"export/reimport.rs"
    s=p.read_text().replace('header(incoming).and_then','header(incoming).as_ref().and_then').replace('let axes = header(&base)','let axes = header(&base).as_ref()')
    s=s[:s.index("fn baseline_for(")]+(a/"baseline.rs").read_text()+s[s.index("/// Re-import a Forma export"):]
    c.write(p,s)
    s=s[:s.index("            let axes = |d:")]+(a/"explicit.rs").read_text()+s[s.index("            b.to_string()"):]
    s=s[:s.index("    let mut tuples:")]+(a/"tuples.rs").read_text()+s[s.index("    let base_of ="):]
    s=s[:s.index("        if !in_base(name)")]+s[s.index("        let overrides ="):]
    s=s[:s.index("        let Some(index) = declared")]+(a/"plan.rs").read_text()+s[s.index("        let (now, decl)"):]
    c.write(p,s)
    p=src/"export_batch.rs"
    s=p.read_text()
    body=s[:s.index("fn judged_on(")]+(a/"batch.rs").read_text()
    body+=s[s.index("pub(crate) enum Planned"):s.index("/// The proposal judged whole")]
    body+=(a/"rounds.rs").read_text()
    c.write(p,body+(a/"own.rs").read_text()+s[s.index("#[cfg(test)]"):])
    return ["export_batch.rs (judgement, selection, settlement actions and own_digest)", "export/refs.rs","export.rs (metadata, contexts, branch, sides, token extensions and diagnoses, resolver document, token trees, pretty JSON and colour objects)", "export_dials.rs (names, sides, label, CSS comparison, candidates, groups, movement and pins)", "export_kinds.rs (kind reads, curves, members and JSON comparison)", "export/reimport.rs (baseline selection, explicit compatibility, tuple assembly and proposal classification)"]
