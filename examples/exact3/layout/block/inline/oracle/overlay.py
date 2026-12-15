from pathlib import Path
here=Path(__file__).resolve().parent
def read(file):return (here/(file+".rs")).read_text()
def sub(s,a,b):
    assert s.count(a)==1,(a,s.count(a))
    return s.replace(a,b)
def wrap(s,name,before,after,indent="    "):
    i=s.index("{",s.index("fn "+name+"("))+1
    j=s.index("\n"+indent+"}",i)
    return s[:i]+before+"let answer=(||{"+s[i:j]+"})();"+after+"answer"+s[j:]
def ahead(s):
    s=sub(s,"let answers = scan.is_some_and","let mut record=held_packet(self,scan.as_deref(),parent,i,contents);let answers = scan.is_some_and")
    s=sub(s,"let mut passed = false;", "record[5]=1;let mut passed = false;")
    s=sub(s,"                    passed\n","                    record[6]=passed as u32;passed\n")
    s=sub(s,"if !answers {","if answers{trace(record,&[2]);}if !answers {")
    s=sub(s,"        }\n        let scan = keeps\n            .as_mut()\n            .and_then(|scan| scan.downcast_mut::<LookAhead>())?;", """            let new=keeps.as_ref().unwrap().downcast_ref::<LookAhead>().unwrap();
            trace(record,&[0,new.at as u32,new.next_only as u32]);
        }
        let scan=keeps.as_mut().and_then(|scan|scan.downcast_mut::<LookAhead>())?;""")
    s=sub(s,"if scan.entered.pop().is_some() {","let r=packet(&[1,scan.level as u32,scan.entered.len() as u32,contents as u32]);if scan.entered.pop().is_some() {trace(r,&[1,scan.level as u32]);")
    s=sub(s,"if scan.level == 0 || !contents {","if scan.level == 0 || !contents {trace(r,&[0,scan.level as u32]);")
    s=sub(s,"scan.level -= 1;","scan.level-=1;trace(r,&[2,scan.level as u32]);")
    s=sub(s,"let none = s.display", "let mut row=sibling(self,s,boxless,inside,scan.next_only,at);let none=s.display")
    s=sub(s,"let Some(renders) = scan.text_scan.step(ctx.tree, c) else {","trace(row,&[3]);let Some(renders)=scan.text_scan.step(ctx.tree,c) else {row[7]=1;trace(row,&[]);")
    s=sub(s,"                !renders","                row[7]=2+renders as u32;!renders")
    s=sub(s,"if place && scan.next_only {","if place && scan.next_only {trace(row,&[1]);")
    s=sub(s,"scan.found = Some(is_inline(s) || wrapper);","scan.found = Some(is_inline(s) || wrapper);trace(row,&[1+scan.found.unwrap() as u32]);")
    s=sub(s,"if enters {","trace(row,&[4,place as u32,scan.entered.last().map_or(scan.at,|a|a.1) as u32,enters as u32,whole(self) as u32]);if enters {")
    return s+'\nuse crate::inline::trace;\n'
def paragraph(s):
    s=sub(s,"let opened = positioned(s)","let mut row=child_packet(s,self,f);let reply=(||{let opened = positioned(s)")
    s=sub(s,"let Some(follows) = follows(f, ctx) else {","row[11]=1;let Some(follows)=follows(f,ctx) else {")
    s=sub(s,"placed = follows;","row[11]=2+follows as u32;placed=follows;")
    s=sub(s,"f.bump();\n                FlowChild::Box(n)","""f.bump();Ok(FlowChild::Box(n))})();
        let tag=match reply{Ok(FlowChild::Box(_))=>1,Ok(FlowChild::End)=>0,Ok(FlowChild::Advanced)=>4,Err(_)=>2,_=>unreachable!()};
        trace(row,&[tag,self.opener as u32,self.inline_met as u32]);return reply""")
    return s
def install(work,record,extra=False):
    src=work/"layout/block/src"
    ip=src/"inline.rs"
    lp=src/"lookahead.rs"
    s=ip.read_text()
    l=lp.read_text()
    if record:
        l=ahead(l)
        from collect_trace import install as collect_trace
        from pass_trace import install as pass_trace
        from commands import add
        s=add(pass_trace(collect_trace(paragraph(s),sub,wrap),sub,wrap),sub)+read("record")
        if extra:s+=read("extra")
    else:
        l=l[:l.index("impl MeasuredBlockFrame")].replace("passed: Vec<(NodeKey, usize)>","passed: Vec<u32>")+read("adapter/lookahead")
        s=adapter(s)
        line=src/"line_output.rs"
        line.write_text(entries(line.read_text()))
    lp.write_text(l+read("adapter/ahead_pack"))
    ip.write_text(s+read("adapter/pack"))

def entries(s):
    return s.replace("BTreeMap<NodeKey, FragmentId>", "crate::inline::Entries<NodeKey, FragmentId>").replace(
        "BTreeMap<NodeKey,FragmentId>","crate::inline::Entries<NodeKey,FragmentId>").replace(
        "HashMap<NodeKey, u32>","crate::inline::Entries<NodeKey, u32>").replace(
        "HashMap<NodeKey,u32>","crate::inline::Entries<NodeKey,u32>").replace(
        "HashMap<usize, Vec<","crate::inline::Entries<usize, Vec<").replace(
        "HashMap<usize,Vec<","crate::inline::Entries<usize,Vec<").replace(
        "indices.entry(piece.node).or_default()","indices.slot(piece.node)")
def adapter(s):
    # Preserve declarations and typed constructors for external stores.
    prefix=entries(s[:s.index("fn start(")])
    new=s[s.index("impl Paragraph {"):s.index("    fn text(")]
    new=new.replace("intrinsic: bool,\n        run_index: u32,","d: Out,").replace("minimum_items: intrinsic","minimum_items: (d[3]!=0)")
    new=new.replace("BTreeMap::new()","Entries::new()").replace("HashMap::new()","Entries::new()")
    new=new.replace("opener: text.is_none(),","opener:d[4]!=0,").replace("inline_met: text.is_some(),","inline_met:d[5]!=0,")
    new=new.replace("run_index,","run_index:d[1],").replace("plain_cacheable: true,","plain_cacheable:d[6]!=0,")
    stream=s[s.index("    fn push("):s.index("    fn intern_style(")]
    return prefix+read("adapter/bridge")+new+stream+read("adapter/collect")+read("adapter/pass")
