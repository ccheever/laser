from pathlib import Path
import os
import struct
release_cases=os.getenv('TE_SELECTION_RELEASE')=='1'
folder=Path(__file__).parent
support=["shared.lsrk","shared/flow.lsrk","vendor/base/007/text.lsrk","flow/whitespace.lsrk","vendor/base/007/libm/integral.lsrk","vendor/base/007/libm/remainder.lsrk","vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk"]
probes={"driver":"lines.rs","intrinsic":"lines.rs","offers":"lines.rs","choices":"lines/balance.rs","hyphens":"lines/hyphen.rs"}
bypassed=["Settings, height, tabs, exclusions, break partition, plain measurement, scan admission, closing edges, publication and binary refit","Intrinsic requests, glyph traversal, minimum width, paragraph direction, tab advance, candidate action, settled width with edge and discretionary contributions","Greedy fallback, candidate scheduling, pair resume, forced prefixes, choice validation and output progression","Soft hyphen scan, visibility, hidden piece, selection extension and displacement"]
mutations=[]
def slots(engine):
    path=engine/"items.rs"
    path.write_text(path.read_text()+"""
impl Cell {
    pub(crate) fn selection_bits(self) -> u32 { self.ch_and_tag }
}
""")

def observe(engine):
    if engine.parents[2].name=="recording":
        page=engine/"lines.rs"
        before=page.read_bytes()
        import runpy
        try: runpy.run_path(str(folder/"harvest.py"))["harvest"](engine)
        finally: page.write_bytes(before)
    slots(engine)
    p=engine/"lines.rs"
    manifest=engine.parent/"Cargo.toml"
    manifest.write_text(manifest.read_text()+'\n[dev-dependencies]\nlibm = "=0.2.16"\n')
    s=p.read_text()
    tab=s[s.index("impl TabStop {"):s.index("/// Candidate ends increase")]
    tab=tab[:tab.index("            #[cfg")]+tab[tab.index("            let rem = {"):]
    candidate=s[s.index("    if !fits_line && has_any"):s.index("\n}\n\nimpl Measure")]
    candidate=candidate.replace("p.after_hanging_space_with(end, p.settings)","hang").replace("wrap_before_newline(p, start, end, used, width)","wrap")
    width=s[s.index("        let edges = edge_prefix"):s.index("\n    }\n}",s.index("        let edges = edge_prefix"))]
    width=width.replace("self.x","x").replace("self.origin","origin").replace("self.settled","0").replace("p.prefix","prefix").replace("p.spaced_hyphen(self.start, end)","hyphen")
    p.write_text(s+"\n#[cfg(test)]\n"+tab.replace("fn advance","fn te_libm_advance")+"""
#[cfg(test)]
fn te_action(b:BreakPoint,has_any:bool,fits_line:bool,hang:bool,wrap:bool)->CandidateAction{
"""+candidate+"""
}
#[cfg(test)]
fn te_width(x:f64,origin:f64,prefix:&[f64],edge_prefix:&[f64],removed_edge_prefix:&[f64],soft:bool,hyphen:Option<&SpacedHyphen>)->Option<f64>{
let end=3;let fit_end=2;
"""+width+"\n}\n")
    minimum=s[s.index("    fn minimum_segment_width"):s.index("    fn try_intrinsic_segment")]
    minimum=minimum[:minimum.index("        #[cfg")]+minimum[minimum.index("        let ceil = libm::ceil;"):]
    with p.open("a") as out:
        out.write("\n#[cfg(test)]\nimpl Prepared {\n"+minimum.replace("fn minimum_segment_width","fn te_minimum_libm")+"}\n")
    p=engine/"lines/balance.rs"
    s=p.read_text()
    test=s[s.index("                chosen.len() =="):s.index(',\n                "invalid balanced')]
    test=test.replace("self.greedy.len()","count").replace("candidates.len()","limit")
    p.write_text(s+"\n#[cfg(test)]\nfn te_choice(chosen:&[usize],count:usize,limit:usize)->bool{\n"+test+"\n}\n")

    admit=s[s.index("                    if p.allowed(&b)"):s.index("                        self.candidates.push(b);")]
    admit=admit[:admit.index("|| self")]+"|| greedy) {"
    admit=admit.replace("p.allowed(&b)","allowed")
    p.write_text(p.read_text()+"\n#[cfg(test)]\nfn te_allow(b:BreakPoint,allowed:bool,greedy:bool)->u32{\n"+admit+"1+u32::from(b.kind==BreakKind::Forced)}else{0}}\n")
    p=engine/"lines/hyphen.rs"
    s=p.read_text()
    test=s[s.index("    let following = if same_text"):s.index("    Some((end, following))")]
    p.write_text(s+"\n#[cfg(test)]\nfn te_following(same_text:bool,trailing_item:bool,same_start:bool,hanging:bool)->Following{\n"+test+"following}\n")

def platform_error(base):
    data=(base/"offers.bin").read_bytes()
    pos=count=changed=maximum=0
    def key(x): return (1<<64)-1-x if x>>63 else x+(1<<63)
    while pos<len(data):
        size=4*struct.unpack_from("<I",data,pos)[0]
        pos+=4
        if struct.unpack_from("<I",data,pos)[0]==0:
            count+=1
            a,b=struct.unpack_from("<2Q",data,pos+size-16)
            changed+=int(a!=b)
            maximum=max(maximum,abs(key(a)-key(b)))
        pos+=size
    assert pos==len(data) and count>0
    data=(base/"intrinsic.bin").read_bytes()
    pos=n=diff=delta=0
    while pos<len(data):
        length,op=struct.unpack_from("<II",data,pos)
        if op==0:
            a,b=struct.unpack_from("<ii",data,pos+32)
            diff+=int(a!=b)
            delta=max(delta,abs(a-b))
            n+=1
        pos+=length*4+4
    assert pos==len(data) and n
    return dict(ceil=dict(inputs=n,different=diff,max_raw_delta=delta),operation="tab rem_euclid",libm="0.2.16",inputs=count,different=changed,max_output_ulp=maximum)
def stage(engine):
    slots(engine)
    adapter=folder/"adapter"
    def edit(name,a,b,source,anchor=""):
        p=engine/(name+".rs")
        s=p.read_text()
        i=s.index(a,s.index(anchor))
        p.write_text(s[:i]+source+s[s.index(b,i):])
    edit("lines","        if first >= end","\n    }","""        engine_k::te_minimum_width(used_unit.raw(),self.flow.byte(first).try_into().unwrap(),
            self.flow.byte(end).try_into().unwrap(),run.run.bytes.start.try_into().unwrap(),run.run.bytes.end.try_into().unwrap(),
            run.run.level.0.into(),!self.tabs().is_empty(),!self.edge_prefix().is_empty(),
            self.prefix[self.flow.index(run.run.bytes.start)],self.prefix[first],self.prefix[end])
            .map(LayoutUnit::from_raw).unwrap()""","fn minimum_segment_width")
    edit("lines","            let has_spacing =", "        }\n        Some(x - indent)",(adapter/"glyph.rs").read_text())
    edit("lines","        let fast_ok =", "\n    }",(adapter/"intrinsic.rs").read_text(),"fn intrinsic(")
    def lines(a,b,value,anchor=""):
        edit("lines",a,b,value,anchor)
    def rust(name):
        return (adapter/(name+".rs")).read_text()
    lines("    LayoutUnit::saturating_from_f64","\n}","""    let value=engine_k::te_selection_unit(px,r as u32).unwrap();
    if value.diagnostic!=0 { panic!("defined layout length: NanInput"); }
    LayoutUnit::from_raw(value.raw)""")
    lines("        Self {","\n    }","""        let settings=engine_k::te_settings_default(0).unwrap();
        Self {
            width: LayoutUnit::from_raw(settings.width),
            indent: LayoutUnit::from_raw(settings.indent),
            tab_size: f64::from_bits(settings.tab_size_bits),
            direction: [Direction::Ltr,Direction::Rtl][settings.direction as usize],
            joining: [Joining::VirtualJoiner,Joining::WholeRun][settings.joining as usize],
            vertical_calc: alloc::rc::Rc::new([]),
            #[cfg(debug_assertions)]
            omitted: {assert_eq!(settings.omitted,u32::MAX); None},
        }""","impl Default for Settings")
    lines("        #[cfg(debug_assertions)]","\n    }","""        #[cfg(debug_assertions)]
        let omitted = self.omitted.map_or(u32::MAX,|v|v as u32);
        #[cfg(not(debug_assertions))]
        let omitted = u32::MAX;
        engine_k::te_selection_applies(rule as u32,omitted).unwrap()""","fn applies(")
    lines("        for (i, style)","\n    }","""        let mut i=0;
        let count=styles.len().try_into().unwrap();
        loop {
            match engine_k::te_settings_admit(i,count,false,false,false).unwrap() {
                0 => return self.resolve_indent(styles,basis,calc),
                action @ (1|2) => self.admit_style(&styles[i as usize], action==1)?,
                _ => unreachable!(),
            }
            i+=1;
        }""","fn admit(")
    lines("        if let Some(name)","\n        Ok(())","""        let error=style.properties.as_ref()
            .and_then(|p|p.unsupported(style,root.then_some(writing)));
        if engine_k::te_settings_admit(0,1,error.is_some(),false,false).unwrap()==3 {
            return Err(LayoutRefusal::UnlinkedSolver(error.unwrap()));
        }""","fn admit_style(")
    lines("        if let Some(properties)","\n        Ok(())","""        let props=styles.first().and_then(|s|s.properties.as_ref());
        let custom=props.is_some_and(|p|p.indent!=TextIndent::default());
        if engine_k::te_settings_admit(0,0,false,props.is_some(),custom).unwrap()==4 {
            self.indent=props.unwrap().resolve_indent(basis,calc)?;
        }""","fn resolve_indent(")
    lines("    s.used_line_height()", "\n}","""    let value=s.used_line_height();
    engine_k::te_selection_height(value.is_some(),value.unwrap_or_default().raw(),
        m.ascent,m.descent,m.line_gap).unwrap()""")
    lines("        let mut fit_end =", "        let edge_prefix =",rust("measure"),"pub(super) fn through")
    lines("    if end < start + 3","\n}","""    let newline=end.wrapping_sub(1);
    let space=end.wrapping_sub(2);
    let mode=|at:usize|p.flow.cells.get(at).is_some_and(|_|p.styles[p.flow.style(at)].white_space==WhiteSpace::BreakSpaces);
    let c=p.flow.cells.get(newline);
    engine_k::te_selection_wrap(start.try_into().unwrap(),end.try_into().unwrap(),p.settings.applies(PlaceRule::WrapBeforeNewline),
        c.is_some_and(|v|v.is_forced_break()),mode(newline),c.is_some_and(|v|p.flow.opens_inline_at(v.byte())),
        p.flow.cells.get(space).is_some_and(|v|v.ch()==' '),
        p.break_space_items().binary_search_by_key(&newline,|v|v.end).is_ok(),mode(space),
        selection_level(p,space.wrapping_sub(1)),selection_level(p,space),
        used,p.prefix.get(newline).copied().unwrap_or_default(),p.prefix.get(space).copied().unwrap_or_default(),width).unwrap()""","fn wrap_before_newline")
    lines("    if end < 2", "\n}","""    let i=end.wrapping_sub(1);
    let c=p.flow.cells.get(i);
    engine_k::te_selection_closing(end.try_into().unwrap(),p.trim_end_at(end).try_into().unwrap(),
        p.flow.cells.get(end).is_some_and(|v|v.is_atomic()),p.edge_width_at(i).1,
        c.is_some_and(|v|v.ch()==' '),c.is_some_and(|_|whitespace::phase_two(p.styles[p.flow.style(i)].white_space)==whitespace::Trailing::Remove),
        selection_level(p,i.wrapping_sub(1)),selection_level(p,i),
        used,p.prefix[end],p.prefix.get(i).copied().unwrap_or_default(),width).unwrap()""","fn closing_edge_overflows_before_atomic")
    lines("        loop {", "    fn candidate(",rust("events"),"fn next_ref(")
    lines("        if self.start == p.flow.cells.len()", "        let byte =", """        match self.selection_event(p,0,0,bands.is_some(),LayoutUnit::ZERO) {
            0 => return Poll::Ready(None),
            3 => return self.render(p,shaper,budget),
            1|2 => (),
            _ => unreachable!(),
        }
""","fn candidate(")
    lines("            let hint = self.break_cursor;", "            let next = p.next_filtered_break",rust("seek"))
    lines("            let indent = if self.continuation", "            // Tab stops", """            let indent=engine_k::te_selection_indent(self.continuation as u32,p.settings.indent.raw()).unwrap();
""","fn candidate(")
    lines("        let plain_measure =", "        let prefix_start =", """        let plain_measure=engine_k::te_selection_plain(!p.tabs().is_empty(),!p.edge_prefix().is_empty(),
            !p.spaced_hyphens().is_empty(),p.flow.has_place,!p.itemization.boxes.is_empty()).unwrap();
""")
    lines("                let fit_end = p.trim_end_at(end).max", "            } else {", """                let fit_end=engine_k::te_selection_fit(scan.measure.start.try_into().unwrap(),end.try_into().unwrap(),
                    p.trim_end_at(end).try_into().unwrap()).unwrap() as usize;
                engine_k::te_selection_advance(scan.measure.origin,prefix_start,p.prefix[fit_end]).unwrap()
""","let used = if plain_measure")
    lines("            let mut fits_line = fits(used, scan.width);", "            if fits_line && soft", """            let mut fits_line=engine_k::lu_fits(used,scan.width).unwrap();
""")
    lines("            let tab_origin =", "            let mut segment",rust("bands"))
    lines("                let h = unit(height", "                self.probe_height =", """                let h=LayoutUnit::from_raw(engine_k::te_selection_probe(height(p.strut,&p.styles[0]),self.probe_height.raw()).unwrap());
                if h.raw()==0 { panic!("defined layout length: NanInput"); }
""")
    lines("                    let width = right.to_f64()", "                }) {", """                    let band=geometry(left,right,false);
                    band.full!=0 || engine_k::lu_fits(Measure::new(p,self.start,band.tab)
                        .through(p,end,false,&mut Budget::new(u32::MAX)).unwrap()+indent,band.span).unwrap()
""")
    lines("                        let width = (right - left)", "                        let mut b =", """                        let band=geometry(left,right,true);
                        let width=band.width;
                        let origin=band.origin;
""")
    lines("                    self.block = self.block.add(h);","                    continue;", """                    assert_eq!(self.selection_event(p,2,0,true,h),4);
""")
    lines("                if (end <= scan.leading", "                    scan.next += 1;", """                if engine_k::te_selection_scan(b.kind as u32,end.try_into().unwrap(),scan.leading.try_into().unwrap(),
                    p.allowed_with(&b,p.settings.joining)).unwrap()==0 {
""")
    lines("            let index = match render.attempt", "            let paint = render.paint",rust("render"))
    lines("            let fits = fits(used, render.width);","struct Render {",rust("painted"))
    lines("impl Render {","#[cfg(test)]\nmod scheduling_tests;", "")
    page=engine/"lines.rs"
    s=page.read_text()
    for old,new in [
        ("tab_origin(left, right) - origin","band.tab - origin"),
        ("tab_origin(segment.0, segment.1)","geometry(segment.0,segment.1,false).tab"),
        ("segment.0.to_f64() + indent","geometry(segment.0,segment.1,false).origin"),
        ("segment.1.to_f64() - segment.0.to_f64() - indent","geometry(segment.0,segment.1,false).width"),
        ("choices: vec![next],","choices: vec![next],"),
        ("attempt: Attempt::Last,", "attempt: engine_k::te_selection_refit(1).unwrap(),"),
        ("            choices,\n            earlier,\n            attempt: engine_k::te_selection_refit(1).unwrap(),",
         "            attempt: engine_k::te_selection_refit(choices.len().try_into().unwrap()).unwrap(),\n            choices,\n            earlier,"),
        ("attempt: Attempt,", "attempt: engine_k::TeSelectionRefit,"),
        ("best_line: Option<(usize, Line)>","best_line: Option<Line>"),
    ]:
        assert old in s,old
        s=s.replace(old,new)
    page.write_text(s)
    edit("lines","        if self.flow.cells.is_empty()", "\n    }", """        let i = self.flow.index(line.bytes.start);
        if engine_k::te_line_direction(i.try_into().unwrap(),self.flow.cells.len().try_into().unwrap(),
            self.base_at(i) as u32,self.settings.direction==Direction::Rtl).unwrap() {
            Direction::Rtl
        } else { Direction::Ltr }""", "pub fn line_direction")
    edit("lines","        let at = unit(x,", "    }\n}", """        let value=engine_k::te_tab_advance(x,self.interval,self.minimum).unwrap();
        if value.is_nan() { panic!("defined layout length: NanInput"); }
        value
""","impl TabStop")
    edit("lines","    if !fits_line && has_any","}\n\nimpl Measure",(adapter/"candidate.rs").read_text())
    edit("lines","        let edges = edge_prefix","    }\n}",(adapter/"offer.rs").read_text())
    edit("lines/balance","#[derive(Default)]", "impl Prepared {",(adapter/"balance.rs").read_text())
    edit("lines/hyphen","    let style = flow.style(cell);","\n}",(adapter/"following.rs").read_text())
    edit("lines/hyphen","    p.spaced_hyphen(start, end)", "\n}", """    let target=Discretionaries::from_prepared(p).find(start,end,p.flow.cells.len()).map(|h|h.cell);
    engine_k::te_hidden_piece(cell.try_into().unwrap(), target.unwrap_or(u32::MAX),
        p.styles[p.flow.style(cell)].white_space as u32,
        selection_level(p,cell.wrapping_sub(1)),
        selection_level(p,cell+1)).unwrap()""")
    edit("lines/hyphen","        let space = self.cell + 1;", "\n    }",(adapter/"extension.rs").read_text())
    edit("lines/hyphen","        match self {","    }\n}", "        engine_k::te_shows(self as u32,through_spaces,available).unwrap()\n","impl Following")
    edit("lines/hyphen","    cell + 1 < end", "\n}", """    engine_k::te_displace(cell.try_into().unwrap(),end.try_into().unwrap(),p.flow.opens_inline_at(p.flow.byte(end)),
        word,p.prefix[cell+1],p.prefix[end],available).unwrap()""","fn decoration_displaces")

    import runpy
    runpy.run_path(str(folder/"storage.py"))["stage"](engine)

mutations=[
 ("extent","h.cell>=h.end","h.cell>h.end"),
 ("hint","if hint>=count:", "if hint>count:"),
 ("partition","if current<=byte:", "if current<byte:"),
 ("plain","return not (tabs or edges or hyphens or places or boxes)", "return not (tabs or edges or hyphens or places)"),
 ("fast_advance","(origin+(last-first))-origin", "(origin+(last+first))-origin"),
 ("indent_total","return indent+used","return indent-used"),
 ("default","tab_size_bits: f64_to_bits(8.0)","tab_size_bits: f64_to_bits(7.0)"),
 ("admit","if properties and custom","if properties or custom"),
 ("omitted","return rule!=omitted","return rule==omitted"),
 ("leading","if end<=leading: return 0","if end<leading: return 0"),
 ("atomic","through-edge<=width","through-edge<width"),
 ("wrap","end-start<3","end-start<=3"),
 ("settle_tab","m.settled=at+1","m.settled=at"),
 ("retry","height>job.probe_height","height>=job.probe_height"),
 ("band","tabs and rtl and applies","tabs and rtl or applies"),
 ("refit","s.high-=1","s.high-=0"),
 ("reuse","s.cached==s.index","s.cached!=s.index"),
 ("direction","index>=cells","index>cells"),
 ("tab","distance<minimum","distance<=minimum"),
 ("stop","if not fits and any","if not fits or any"),
 ("hang","if not fits and hang","if fits and hang"),
 ("force","kind==1 and wrap","kind==3 and wrap"),
 ("settled","row[4]-row[2]","row[4]+row[2]"),
 ("soft","if soft: edges","if not soft: edges"),
 ("extend","extended>used","extended<used"),
 ("length","as_u64(chosen.len)!=count","as_u64(chosen.len)==count"),
 ("order","chosen[i]<=previous","chosen[i]<previous"),
 ("final","previous==limit","previous!=limit"),
 ("greedy","kind==2 and not greedy","kind==2 and greedy"),
 ("prefix","kind==1: return 2","kind==2: return 2"),
 ("trailing","if trailing: return 2","if trailing: return 3"),
 ("hanging","not start and hanging","start and hanging"),
 ("visibility","kind==1 and not lu_fits","kind==1 and lu_fits"),
 ("rounded","te_selection_ceil(b-a)==measured","te_selection_ceil(b-a)!=measured"),
 ("cluster","cluster==byte","cluster!=byte"),
 ("rtl","return count-1-index","return index"),
 ("chunk","s.limit+=128","s.limit+=127"),
 ("pending","left!=s.left","left==s.left"),
 ("fallback","s.greedy<=maximum","s.greedy<maximum"),
 ("kept","blank and mode==5","blank and mode==4"),
 ("joined","s.level==level","s.level!=level"),
 ("outside","if te_slot_outside(row):","if not te_slot_outside(row):"),
 ("piece","before==after","before!=after"),
 ("gap","level!=255 and (level&1)!=0","level!=255 and (level&1)==0"),
 ("advance","if base==1: advance","if base==0: advance"),
 ("displace","word+extra","word-extra"),
]
