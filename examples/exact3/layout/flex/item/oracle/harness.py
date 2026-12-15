"""Observe calls inside a disposable pin copy. Never change a test body."""
import re
import shutil
from pathlib import Path
from workspace import HERE, OUT, mirror, suite
from geo import project, wrap, WIRE

BASE=HERE/"item/oracle"
WALKS=["natural_height_item","natural_width_item"]
FRAGS=["natural_fragment_matches","natural_width_fragment_matches"]

def project_geometry(src):
    path=src/"geometry.rs"
    body=path.read_text()
    if "fn style_words(" not in body:
        body+="\n"+WIRE.read_text()
    body=re.sub(r'(?m)^fn (raw|bits|style_words|metric_words|state_words|len_words|calc_words|check|alignment|u)\(',r'pub(crate) fn \1(',body)
    body=body.replace("    fn read(m: &MetricWords)","    pub(crate) fn read(m: &MetricWords)")
    path.write_text(body)

def observe():
    work=mirror("geoitemref")
    project(work)
    src=work/"layout/flex/src"
    project_geometry(src)
    path=src/"item.rs"
    body=path.read_text()
    assert body.count("for &c in children {")==2
    body=body.replace("for &c in children {","for (i,&c) in children.iter().enumerate() {\n        see_node(Some((node,i)),tree,arena,c,tree.style(c));")
    body=re.sub(r'arena.set_natural_flag\((\w+), g, (\w+), (\w+)\);',r'see_write(\1,\2,\3); \g<0>',body)
    for op,name in enumerate(WALKS):
        body=wrap(body,name,0,"see_node(None,tree,arena,node,s);",f"see_end({op},answer);")
    for op,name in enumerate(FRAGS,2):
        body=wrap(body,name,0,"",f"save_item({op},&frag_words(arena,id,target,style),&[answer as u32]);")
    from methods import VALUES,projection
    body=wrap(body,"new",0,"","save_new(&new_words(parent,s,c,calc,empty_box),answer.as_ref());")
    body=wrap(body,"non_scrolling_overflow",0,"","save_item(5,&style_words(s,[None;2],None,&CalcTable::default(),false),&[answer as u32]);")
    for op,(name,args,expected) in enumerate(VALUES,6):
        body=wrap(body,name,0,"let before="+projection(args)+";",f"save_item({op},&before,&{expected});")
    from methods import QUESTIONS
    for op,(name,args,expected) in enumerate(QUESTIONS,18):
        body=wrap(body,name,0,"let before="+args+";",f"save_item({op},&before,&{expected});")
    body+=(BASE/"adapter/space.rs").read_text()
    body+=(BASE/"adapter/wire.rs").read_text()
    body+="\n"+(BASE/"adapter/tree.rs").read_text()+(BASE/"observe.rs").read_text()
    path.write_text(body)
    shutil.copyfile(HERE/"oracle/trace.rs",src/"trace.rs")
    with (src/"lib.rs").open("a") as f: f.write("\nmod trace;\n")
    raw=OUT/"item.tsv"
    raw.write_text("")
    return suite(work,env={"FX_TRACE":str(raw)})

if __name__=="__main__":
    observe()

def replace(body,name,code):
    m=re.search(r'(?m)^( *)(?:pub(?:\(crate\))? )?fn '+name+r'\(',body)
    assert m,name
    start=body.index("{",m.end())
    end=body.index("\n"+m[1]+"}",start)
    return body[:start+1]+"\n"+code+body[end:]


def adapt(src):
    from methods import VALUES,QUESTIONS,projection
    project_geometry(src)
    path=src/"item.rs"
    original=path.read_text()
    # Retain only type declarations, signatures and the test module.
    body=original[:original.index("fn keyword_size")]
    body=body[:body.index("    fn fit_inline_question_slow")]+body[body.index("    pub fn fitted_inline"):]
    body=body.replace("    #[cold]\n    #[inline(never)]\n    pub fn fitted_inline","    pub fn fitted_inline")
    body=replace(body,"new","""let mut v=[0;55];
check(flex_k::fx_item_new(&new_words(parent,s,c,calc,empty_box),&mut v).unwrap())?;
Ok(unpack_item(node,None,&v))""")
    body=replace(body,"child_answer","""let tag=match ctx.child {Some(Ok(FrameAnswer::Intrinsic(_)))=>1,Some(Ok(FrameAnswer::Layout(_)))=>2,_=>0};
flex_k::fx_child_answer(tag).expect("a flex child refusal ends the job before its parent resumes");
ctx.child.unwrap().unwrap()""")
    write="*self=unpack_item(self.node,self.final_id,&v);"
    read=[write,"FlexItem{base:u(v[0]),min:u(v[1]),max:u(v[2]),grow:f32::from_bits(v[3]),shrink:f32::from_bits(v[4])}",
          "(v[0] as i64)|((v[1] as i64)<<32)","u(v[0])","(v[0]!=0).then(||u(v[1]))","u(v[0])",
          write,write,"v[0]!=0","v[0]!=0","v[0]!=0","u(v[0])"]
    for op,(name,args,_) in enumerate(VALUES,6):
        call=f"let mut v=[0;55]; flex_k::fx_item_value({op},&{projection(args)},&mut v).unwrap();"
        body=replace(body,name,call+read[op-6])
    decode=["unpack_input(&v,tree,node,space.env)","unpack_space(&v,s.writing,env)",
        "(count!=0).then(||(u(v[17]),unpack_question(&v,self.node,s,env,Some(ctx.tree))))",
        "unpack_question(&v,self.node,s,env,Some(ctx.tree))","unpack_question(&v,self.node,s,env,None)",
        """if count==0{return None;}
let env=match kind{ QuestionKind::Layout(x)|QuestionKind::Measure(x)=>x.env,_=>unreachable!() };
*kind=QuestionKind::Intrinsic(unpack_input(&v,tree,self.node,env));
Some(unpack_available(v[16]-1,v[17]))"""]
    for op,(name,args,_) in enumerate(QUESTIONS,18):
        result="count" if op in (20,23) else "_"
        call=f"let mut v=[0;18]; let {result}=flex_k::fx_item_question({op},&{args},&mut v).unwrap();"
        body=replace(body,name,call+decode[op-18])
    for name,code in [
        ("non_scrolling_overflow","flex_k::fx_non_scrolling(&style_words(s,[None;2],None,&CalcTable::default(),false)).unwrap()"),
        *[(name,"walk("+str(bool(i)).lower()+",tree,arena,node,s)") for i,name in enumerate(WALKS)],
        *[(name,"flex_k::fx_fragment_matches("+str(bool(i)).lower()+",&frag_words(arena,id,target,style)).unwrap()") for i,name in enumerate(FRAGS)]
    ]:
        pos=original.index("pub(crate) fn "+name+"(")
        body+=original[pos:original.index("{",pos)+1]+"\n"+code+"\n}\n"
    for name in ("tree","walk","wire","space","read"):
        body+="\n"+(BASE/f"adapter/{name}.rs").read_text()
    path.write_text(body+"\n"+original[original.index("#[cfg(test)]"):])
