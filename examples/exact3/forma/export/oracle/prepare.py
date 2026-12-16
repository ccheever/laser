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
    tracer.proposals(c,dst)
    tracer.narrow(c,dst)
    tracer.decisions(c,dst)
    inputs = set()
    for stem in ("export", "export_dials", "scale"):
        text = (root / f"tests/it/{stem}.rs").read_text()
        inputs.update(re.findall(r'"([^"\\\n]*(?:light|dark))"', text))
    c.write(dst/"contexts.rs", "&["+ ",".join('"'+s+'"' for s in sorted(inputs))+"]")
    path = dst/"export.rs"
    body=path.read_text()
    short=body[body.index("fn written_colour"):body.index("/// A colour value as the colour it reads as")]
    c.write(path,body+short.replace("fn written_colour","pub(crate) fn short_colour").replace("short.or_else(|| colour(value))","short"))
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
    c.write(path,re.sub(r"(?m)^fn (keyword_curve|bezier|members|shadow_sides)\(", r"pub(crate) fn \1(",path.read_text()))
    c.write(path,path.read_text()+(local/"adapter/read.rs").read_text().split("// entry")[0])
    c.write(path,path.read_text()+(local/"adapter/written.rs").read_text().split("// entry")[0])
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
    s=s.replace("alike, last_by_name, read_css, Lasts","alike, read_css").replace("pub(crate) use refs::ByContext;","").replace("use std::collections::HashMap;","")
    s=s.replace("counted, dtcg::colour, Import", "counted, Import")
    s=s[:s.index("pub fn is_own(")]+(a/"metadata.rs").read_text()+s[s.index("/// A colour object as Forma writes it"):]
    s=s[:s.index("pub(crate) fn contexts(")]+projection()+s[s.index("fn side("):s.index("/// The line of token")]
    half=Path("color/oracle/colorpack.rs").read_text().split("fn cfold")[0]
    half+=Path("color/oracle/adapter/fold.rs").read_text().split("    fn folded(")[0].replace("Rgba8{","exact_color::Rgba8{")+"}\n"
    s=s[:s.index("    let pick = |pair:")]+(a/"host.rs").read_text()+s[s.index("    match value {",s.index("fn side(")):]
    s=s.replace("    a == b\n        || matches!", "    crate::export_kinds::alike(a,b)\n        || matches!").replace("        || crate::export_kinds::alike(a, b)","")
    s=s[:s.index("/// Within a space")]+(a/"colour.rs").read_text().replace("// half codec",half)+s[s.index("/// Put `token`"):]
    s=s[:s.index("/// Put `token`")]+(a/"tree.rs").read_text()+s[s.index("/// The export of a checked design"):]
    s=s[:s.index("    // A name another one")]+s[s.index("    let mut errors = Vec::new();"):]
    s=s[:s.index("    for c in &contexts {",s.index("pub fn dtcg("))]+(a/"token.rs").read_text()+s[s.index("    let digest = serde_json::from_str"):]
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
    s=s[:s.index("fn written_colour(")]+"""
fn written_colour(value:&Value)->Option<String>{
    let s=refs::tape(value);
    let answer=refs::receive(|dst|laser_forma::forma_export_byte_colour(&s,dst).unwrap());
    if answer.is_empty(){colour(value)}else{Some(String::from_utf8(answer).unwrap())}
}
"""+s[s.index("/// A colour value as the colour it reads as"):]
    s+=(a/"lookups.rs").read_text()
    proposal=(a/"proposal_input.rs").read_text()
    proposal=proposal[:proposal.index("        let v=value.trim();")]+"        let [a,b]=source_sides(value);\n"+proposal[proposal.index("        json!([pairs"):]
    s+=proposal.replace("tuples.iter().find(|(p,_)|*p==base)", "mode_id(tuples.iter().map(|(p,_)|p),&base).map(|i|&tuples[i])")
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
    text=s[:s.index("pub(crate) fn candidate(")]+offer+s[s.index("pub(crate) struct Dialed"):s.index("impl Dialed {")]
    parts=Path("check/oracle/adapter/compare.rs").read_text().split("impl Loans")[0]
    text+=(a/"equality.rs").read_text().replace("// checker shape codec",parts)
    text+=(a/"group.rs").read_text()+(a/"marks.rs").read_text()
    text+=s[s.index("use crate::export::label;"):s.index("/// Each context's tokens by name")]
    c.write(p,text+(a/"directory.rs").read_text()+s[s.index("#[cfg(test)]"):])
    p=src/"export_kinds.rs"
    s=p.read_text()
    s=s[:s.index("fn dimension(")]+(a/"written.rs").read_text()+(a/"kinds.rs").read_text()+s[s.index("fn num(n:"):]
    s=s[:s.index("fn num(n:")]+(a/"read.rs").read_text()+s[s.index("type Modes ="):]
    c.write(p,s[:s.index("    let kind = |s: &str|")]+(a/"edits.rs").read_text())
    c.write(p,p.read_text().replace("crate::import::dtcg::colour(","crate::export::colour("))
    p=src/"export/reimport.rs"
    s=p.read_text().replace('header(incoming).and_then','header(incoming).as_ref().and_then').replace('let axes = header(&base)','let axes = header(&base).as_ref()')
    s=s[:s.index("fn baseline_for(")]+(a/"baseline.rs").read_text()+s[s.index("/// Re-import a Forma export"):]
    c.write(p,s)
    s=s[:s.index("    let baseline = match explicit")]+(a/"explicit.rs").read_text()+s[s.index("    let axes = header(&base)"):]
    s=s[:s.index("    let mut tuples:")]+(a/"tuples.rs").read_text()+s[s.index("    let base_of ="):]
    s=s[:s.index("    // Each context's tokens by name")]+s[s.index("    // The tuples, each its light"):]
    s=s[:s.index("    let mut names: Vec<String>")]+(a/"names.rs").read_text()+s[s.index("    let (mut declared_as,"):]
    s=s[:s.index("                our.get(context)")]+"""                refs::token(&ours,context,name,true)
"""+s[s.index("                    .map_or((Value::Null, Value::Null)"):]
    s=s.replace("(*their.get(context)?.get(name.as_str())?).clone()", "refs::token(&theirs,context,name,true)?")
    s=s.replace("value(&their, context, name)?.clone()", "value(&theirs, context, name)?")
    s=s[:s.index("    let (mut declared_as,")]+(a/"declarations.rs").read_text()+s[s.index("    let report ="):]
    s=s[:s.index("    let extra: Vec")]+(a/"extra.rs").read_text()+s[s.index("    let mut accepted:"):]
    s=s.replace("names.len() + extra.len()","names.len() + extra_count")
    s=s[:s.index("        if !in_base(name)")]+"""        let declared=(ids[refs::ordinal(&all,&symbols,name).unwrap()] as usize).checked_sub(1);
"""+s[s.index("        let Some(index) = declared"):]
    s=s[:s.index("        let Some(index) = declared")]+(a/"plan.rs").read_text()+s[s.index("        let (now, decl)"):]
    c.write(p,s)
    s=s[:s.index("            let light_moved =")]+(a/"narrow.rs").read_text()+s[s.index("            match line(modes, sides, false)"):]
    c.write(p,s)
    s=s[:s.index("                    match css.strip_suffix")]+"""
                    css[..laser_forma::forma_export_compact(css.as_bytes()).unwrap() as usize].to_owned()
"""+s[s.index("                }\n                Folded::Host(h)"):]
    c.write(p,s)
    s=s[:s.index("        let mut token_ops:")]+(a/"proposals.rs").read_text()+s[s.index("        for modes in narrow {"):]
    c.write(p,s)
    s=s[:s.index("    let under: Vec<&str> = axes")]+"""    let under=dark_axes(&axes);
"""+s[s.index("    let theirs = tokens_by_context"):]
    s=s[:s.index("    let base_of =")]+(a/"base_modes.rs").read_text()+s[s.index("    let tuple_of ="):]
    s=s.replace("tuples.iter().find(|(m, _)| m == modes)", "mode_id(tuples.iter().map(|(m,_)|m),modes).map(|i|&tuples[i])")
    s=s[:s.index("    let modes_of =")]+(a/"context_ids.rs").read_text()+s[s.index("    let all=[&[0u8;4]"):]
    s=s.replace("contexts.iter().any(|(n, _, d)| n == context && *d)", "contexts[context_id(context)?].2")
    s=s[:s.index("        let text_of =")]+"""        let side_text=|b:Option<usize>,dark:bool|{
            let text=b.map_or(&decl.value.value,|i|&decl.whens[i].value.value);
            source_sides(text)[usize::from(dark)].clone()
        };
"""+s[s.index("        let side_of ="):]
    s=s[:s.index("                    if !token_ops")]+"""                    if mode_id(token_ops.iter().filter_map(|op|match op{Op::SetToken{when,..}=>Some(when),_=>None}),&when).is_none(){
"""+s[s.index("                        token_ops.push(Op::SetToken",s.index("                    if !token_ops")):]
    s=s[:s.index("        let line =")]+(a/"line.rs").read_text()+s[s.index("        let candidate = crate::export_dials"):]
    s=s[:s.index("        if taken.unchanged {")]+(a/"verify.rs").read_text()+s[s.index("    };",s.index("        Planned::Pins(pins)")):]
    c.write(p,s)
    s=s[:s.index("    let alone: std::collections::HashSet")]+(a/"disposition.rs").read_text()+s[s.index("    // Past the budget, nothing more is planned:"):]
    s=s.replace("let i = place[token].0;","let i = place(token);").replace("alone.contains(&i)", "route[3*i+2]!=0")
    s=s[:s.index("        match &planned[i] {")]+(a/"literal.rs").read_text()+s[s.index("    let dialed = crate::export_dials::dials"):]
    s=s[:s.index("    let mut own: Vec<")]+(a/"settlement.rs").read_text()+s[s.index("    let counted = counted("):]
    c.write(p,s)
    p=src/"export_batch.rs"
    s=p.read_text()
    body=s[:s.index("fn judged_on(")]+(a/"batch.rs").read_text()
    body+=s[s.index("pub(crate) enum Planned"):s.index("/// The proposal judged whole")]
    body+=(a/"rounds.rs").read_text()
    c.write(p,body+(a/"own.rs").read_text()+s[s.index("#[cfg(test)]"):])
    # The borrowed wire encoders have usize positions. Check the u32
    # offsets here too, before constructing any length-prefixed packet.
    for path in [src/"export/refs.rs",src/"export.rs",src/"export_dials.rs"]:
        text=path.read_text().replace("(out.len()+4+name.len()) as u32",
            "u32::try_from(out.len()+4+name.len()).unwrap()")
        text=re.sub(r"(\b[\w.]+\.len\(\)) as u32",r"u32::try_from(\1).unwrap()",text)
        c.write(path,text)
    return ["export_batch.rs (judgement, blame routing, iteration, selection, settlement actions and own_digest)", "export/refs.rs","export.rs (metadata, contexts, branch, sides, token extensions and diagnoses, resolver document, token trees, pretty JSON, fallback halves and DTCG colour objects)", "export_dials.rs (names, sides, label, CSS comparison, candidates, groups, movement, impact join, fallback, pins and resolver winners)", "export_kinds.rs (kind reads and writes, curves, members, edit grouping, verification and JSON comparison)", "export/reimport.rs (baseline selection, explicit compatibility, tuple assembly, declaration lookup, proposal classification and colour branch edits and selector search and corrective pins and final settlement)"]
