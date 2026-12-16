from pathlib import Path
import struct
folder=Path(__file__).parent
support=["vendor/base/007/text.lsrk","flow/whitespace.lsrk","vendor/base/007/libm/integral.lsrk","vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk","shared.lsrk","shared/flow.lsrk","shared/piece_map.lsrk"]
probes={"trace":"lines/paint.rs","cached":"lines/paint/fast.rs","rectangles":"lines/pieces.rs","groups_walk":"lines/paint/alignment.rs","visual":"lines/paint.rs","metrics":"lines/paint.rs","align":"lines/paint/alignment.rs","glyphs":"lines/paint/fast.rs","pieces":"lines/pieces.rs","ends":"lines/paint/ends.rs"}
release_cases=True
bypassed=[
    "Piece index, order, deduplication, intervals and rectangle geometry",
    "Group traversal, resolved shifts, extents and attachment",
    "Phase and charge driver, cell metrics, width, levels and emission decisions",
    "Content, place and hyphen end walks",
    "Cache admission, span selection, logical advance, range and glyph placement",
]
mutations=[]
def observe(engine):
    manifest=engine.parent/"Cargo.toml"
    manifest.write_text(manifest.read_text()+'\n[dev-dependencies]\nlibm = "=0.2.16"\n')
    # Get both the no_std libm path and the host method in one recording.
    p=engine/"lines/paint.rs"
    s=p.read_text()
    block=s[s.index("pub(super) fn extents("):s.index("pub(super) const STEPS_PER_CHARGE")]
    block=block[:block.index("    #[cfg")]+block[block.index("    let half = libm"):]
    p.write_text(s+"\n#[cfg(test)]\n"+block.replace("fn extents(","fn te_libm_extents("))
    p=engine/"lines/paint/fast.rs"
    s=p.read_text()
    seg=s[s.index("        if !rtl {",s.index("fn logical_used(")):s.index("\n    }\n    pen - origin",s.index("fn logical_used("))]
    p.write_text(s+"\n#[cfg(test)]\nfn te_run(mut pen:f64,run_glyphs:&[Glyph],rtl:bool)->f64{\n"+seg+"\npen}\n")

def platform_error(base):
    data=(base/"metrics.bin").read_bytes()
    pos=count=changed=maximum=0
    while pos<len(data):
        size=4*struct.unpack_from("<I",data,pos)[0]
        pos+=4
        if struct.unpack_from("<I",data,pos)[0]==0:
            count+=1
            a,b,c,d=struct.unpack_from("<4Q",data,pos+size-32)
            changed+=int((a,b)!=(c,d))
            maximum=max(maximum,abs(a-c),abs(b-d))
        pos+=size
    assert pos==len(data) and count>0
    return dict(operation="floor in extents",libm="0.2.16",inputs=count,different=changed,max_output_ulp=maximum)

def stage(engine):
    import runpy
    runpy.run_path(str(folder/'ink.py'))['build'](engine)
    adapter=folder/"adapter"
    base=engine/"lines"
    def edit(name,a,b,source,anchor=""):
        p=base/(name+".rs")
        s=p.read_text()
        i=s.index(a,s.index(anchor))
        p.write_text(s[:i]+source+s[s.index(b,i):])
    # Preserve the original test module verbatim. Only the K cursor survives a poll.
    edit("paint/ends","/// The walks back", "#[cfg(test)]\nmod tests", (adapter/"ends.rs").read_text()+"\n")
    page=engine/"items.rs"
    page.write_text(page.read_text()+"""
impl Cell {
    pub(crate) fn end_slot(self, index: u32) -> engine_k::TeFlowSlot {
        engine_k::TeFlowSlot { index, byte:self.byte, packed:self.ch_and_tag }
    }
}
""")
    page=engine/"lines/paint.rs"
    s=page.read_text()
    initial="ends: Some(Ends::Content { stepped: false }),"
    assert s.count(initial)==1
    page.write_text(s.replace(initial,"""ends: Some(engine_k::te_end_open(
                start.try_into().unwrap(),first.try_into().unwrap(),fit_end.try_into().unwrap(),
                end.try_into().unwrap(),p.flow.has_place,p.flow.has_paint_positions,
                p.settings.applies(PlaceRule::SoftHyphen),b.byte()>=p.flow.text.len()
            ).unwrap()),"""))
    pieces=base/"pieces.rs"
    raw=pieces.read_text()
    pieces.write_text(raw[:raw.index("/// What one rectangle")]+(adapter/"pieces.rs").read_text())
    alignment=base/"paint/alignment.rs"
    raw=alignment.read_text()
    alignment.write_text(raw[:raw.index("#[derive(Clone, Copy, Default)]")]+(adapter/"alignment.rs").read_text()+
                         raw[raw.index("#[cfg(test)]\nmod tests"):raw.index("pub(super) struct Alignment {")])
    edit("paint","    let leading = s.used_line_height()", "pub(super) const STEPS_PER_CHARGE", """    let mut out=[0.;2];
    let h=s.used_line_height();
    assert!(engine_k::te_font_extent(m.ascent,m.descent,m.line_gap,h.is_some(),h.unwrap_or_default().to_f64(),&mut out).unwrap());
    Extent{above:out[0],below:out[1]}
}
""")
    edit("paint","        (self.first..self.fit_end).contains(&i)", "    }\n\n    fn justification_end", """        engine_k::te_expand_space(paint_index(self.first),paint_index(self.fit_end),paint_index(self.skipped_space),paint_index(i),p.flow.cells.get(i).map_or(0,|c|c.ch()as u32)).unwrap()
""","fn justifiable_space")
    edit("paint/fast","pub(in crate::lines) enum CachedRunSlices", "#[cfg(test)]\nmod tests", (adapter/"fast.rs").read_text())
    edit("paint","        self.content_fits = fits", "        self.phase = Phase::Visual(", (adapter/"visual.rs").read_text())
    edit("paint","        match self.order.get(self.visual_cursor)", "    }\n\n    fn finish(", """        let next=self.order.get(self.visual_cursor);
        let i=engine_k::te_paint_snap(paint_index(cell),self.width.leading_end,paint_index(next.copied().unwrap_or_default()),next.is_some()).unwrap();
        i.checked_sub(1).map(|j|edges[j as usize])
""")
    edit("paint","    let cell = flow.cells[i];", "/// The shaping run", """    engine_k::te_paint_range(flow.cells[i].end_slot(paint_index(i)),!flow.source(i).is_empty(),
        settings.applies(PlaceRule::NewlineRange), settings.applies(PlaceRule::TabRange),
        settings.applies(PlaceRule::DirectionalMark)).unwrap()
}
""","fn has_text_range(")

    import runpy
    runpy.run_path(str(folder/"driver.py"))["stage"](page)

mutations=[
 ("align_spare","used-retained\n\tif spare< -0.015625","used-retained\n\tif spare<= -0.015625"),
 ("align_share","share=spare/","share=available/"),
 ("align_hang","x=aligned-(hanging-retained)","x=aligned+(hanging-retained)"),
 ("wrong_slot","row.index!=ask-1","row.index==ask-1"),
 ("trim_limit","if trimmed>te_end_trim","if trimmed>=te_end_trim"),
 ("last_read","if cost==0: return 0","if cost!=0: return 0"),
 ("fit_restore","s.fit=s.original","s.fit=s.first"),
 ("position_rule","positions and soft","positions or soft"),
 ("margin","row[2]-row[5]","row[2]+row[5]"),
 ("fragment","visual==next and not before","visual==next or not before"),
 ("next","if not after: code","if after: code"),
 ("grow","required>row[0]+row[1]","required<row[0]+row[1]"),
 ("include","row[2]-down","row[2]+down"),
 ("floor","base_floor(f64_to_bits","base_trunc(f64_to_bits"),
 ("skip","i!=skipped and cp","i==skipped and cp"),
 ("place","if read and place:","if read and not place:"),
 ("restore","if fit<q[2]: q[4]=1","if fit<q[2]: q[4]=0"),
 ("trails","place or cp==32 or cp==9","place or cp==9"),
 ("hyphen","cp==0xad","cp==0xac"),
 ("read","let read=active and paint","let read=active or paint"),
 ("empty","if fit==0: return 0","if fit==0: return 1"),
 ("rtl","if rtl:\n\t\twhile end>0","if not rtl:\n\t\twhile end>0"),
 ("reverse","data[first-1].cluster==key","data[first-1].cluster!=key"),
 ("forward","data[i].cluster==key","data[i].cluster!=key"),
]
mutations.extend([
    ("relative", "size/5+64", "size/4+64"),
    ("group_anchor","anchor=slot","anchor=parent"),
    ("resolve","s.target+=1","s.target+=2"),
])
mutations.extend([
    ("reverse_edges", "if (info.flags&4)!=0:", "if (info.flags&4)==0:"),
    ("descendant_key", "a.detail==b.detail", "a.detail!=b.detail"),
    ("order_runs", "return a.item<b.item", "return a.item>b.item"),
    ("adjacency", "p.visual+%1==visual", "p.visual+%1!=visual"),
    ("atomic_generation", "a.node_generation==leaf.detail", "a.node_generation!=leaf.detail"),
])
mutations.extend([
    ("glyph_origin", "px: at, mode: LU_TRUNC", "px: at+1.0, mode: LU_TRUNC"),
    ("coverage", "a!=covered", "a==covered"),
    ("simple_base", "base==1 and c.level!=1", "base==1 and c.level==1"),
    ("line_height", "px: ascent+descent, mode: LU_CEIL", "px: ascent-descent, mode: LU_CEIL"),
])
mutations.extend([
    ("cleanup", "job.phase=17", "job.phase=15"),
    ("cursor", "job.cursor>index", "job.cursor>=index"),
    ("release", "if reply==0: job.phase=15", "if reply!=0: job.phase=15"),
])
mutations.extend([
    ("excess", "w.excess=w.excess+edges", "w.excess=w.excess-edges"),
    ("observed_newline", "if i+1==hi and advance", "if i+1!=hi and advance"),
    ("leaf_boundary", "else if tag==2: leaf=2", "else if tag==2: leaf=0"),
    ("soft_level", "else if kind==0: soft=3", "else if kind!=0: soft=3"),
    ("continuation", "and not forced and applies", "and forced and applies"),
])
mutations.append(("excess_kind", "or kind==2) and cp==32 and te_phase_two", "or kind!=2) and cp==32 and te_phase_two"))
mutations.append(("leading_count","if i!=skipped: w.leading_count+=1","if i==skipped: w.leading_count+=1"))
