from pathlib import Path
import re
folder=Path(__file__).resolve().parent
support=["vendor/base/007/text.lsrk","shared.lsrk"]+["vendor/tables/"+p+".lsrk" for p in ("gen_bidi","gen_lb","gen_script","gen_grapheme","trie","bidi","lb","script")]
support+=["vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk","vendor/tables/grapheme.lsrk","core/work.lsrk","core/grapheme.lsrk","shared/flow.lsrk","flow/whitespace.lsrk","flow/items.lsrk"]
probes={"paragraph":"itemize.rs","shape":"shaping.rs","clusters":"shaping.rs","advance":"itemize.rs","scripts":"itemize.rs","safe":"shaping.rs"}
bypassed=["Edge pairing, box contexts, bidi carry, metric splitting and fallback reply publication","Ellipsis, raw glyph equality, isolated requests, retry, validation and projection","Cluster indexing, normalization, queries and glyph intervals","Inline edge advance","Script set intersection, bracket stack, commitment and unwind", "Fallback window selection and oversized grapheme refusal", "Joining and hidden characters, safe bit storage and line cache decision"]
mutations=[]
def observe(engine):
    # Extract the exact expression in fallback_runs for small boundary fixtures.
    p=engine/"itemize.rs"
    s=p.read_text()
    block=s[s.index("        let (target_end, next) = if text.len()"):s.index("        if work.can_wait_for_shaping",s.index("async fn fallback_runs"))]
    p.write_text(s+"""
#[cfg(test)]
fn te_window(text:&str,at:usize,limit:usize,bounds:Option<(Vec<usize>,usize)>)
 ->Result<(usize,usize),exact_layout::LayoutRefusal>{
"""+block+"Ok((target_end,next))}\n")

def stage(engine):
    import runpy
    runpy.run_path(str(folder/"owner.py"))["stage"](engine)
    runpy.run_path(str(folder/"bridge.py"))["stage"](engine)
    adapter=folder/"adapter"
    p=engine/"itemize.rs"
    s=p.read_text()
    s=s.replace("self.decoration.to_f64() + self.margin.to_f64()", "engine_k::te_inline_advance(self.decoration.raw(),self.margin.raw()).unwrap()")
    tags=re.findall(r'^const TT_SC_(\w+): u32=(\d+)',(folder.parents[1]/"vendor/tables/gen_script.lsrk").read_text(),re.M)
    assert [int(i) for _,i in tags]==list(range(179))
    values=", ".join("Script::"+name for name,i in tags)
    s=s[:s.index("/// The open brackets of a flow")]+(adapter/"scripts.rs").read_text().replace("VALUES",values)+s[s.index("fn same_metrics"):]
    w=engine/"work.rs"
    w.write_text(w.read_text().replace("\n    steps: u8,", "\n    pub(crate) steps: u8,", 1))
    items=engine/"items.rs"
    with items.open("a") as f:
        f.write("\nimpl Cell { pub(crate) fn itemize_word(self)->u32 { self.ch_and_tag } }\n")
    s=s.replace("self.contexts.get(cell).copied().flatten()", """
        let id=engine_k::te_itemize_context(self.contexts.len().try_into().unwrap(),cell as u64,cell as u32).unwrap();
        if id==u32::MAX { None } else { self.contexts[id as usize] }
        """)
    i=s.index("fn same_metrics")
    tests=s[s.index("#[cfg(test)]\nmod tests"):]
    s=s[:i]+s[s.index("pub fn itemize(",i):s.index("    let edges = edges(flow",i)]
    s=s.replace("let (scripts, committed_through) = scripts(flow, work).await;",
                "let mut owner = ParagraphRows::new(); let (mut cells, committed_through) = owner.read(flow,Some(bidi),work).await;")
    p.write_text(s+(adapter/"boxes.rs").read_text()+(adapter/"runs.rs").read_text().replace("VALUES",values)+tests)
    p=engine/"shaping.rs"
    s=p.read_text()
    s=s[:s.index('    let text = "…";')]+(adapter/"requests.rs").read_text()+s[s.index("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]"):]
    s=s[:s.index("    a.font == b.font")]+"""
    let rows=|s:&ShapedRun|s.glyphs.iter().map(|g|wire_glyph(Some(g))).collect::<Vec<_>>();
    engine_k::te_runs_glyph_equal(a.font.0,a.font.size().to_bits(),a.glyphs.len().try_into().unwrap(),b.font.0,b.font.size().to_bits(),b.glyphs.len().try_into().unwrap(),&rows(a),&rows(b)).unwrap()
}
"""+s[s.index("pub fn joining_run"):]
    s=s[:s.index("    // Fast synchronous")]+s[s.index("    let mut shape = IsolatedShape::new"):]
    s=s[:s.index("enum ShapeStage")]+(adapter/"isolated.rs").read_text()+s[s.index("    pub(crate) fn step("):s.index("    fn advance(")]+s[s.index("    fn finish(mut self"):]
    i=s.index("    ShapedRun {",s.index("pub(crate) fn empty_run"))
    s=s[:i]+"""    let row=engine_k::te_empty_run(font.0,font.size().to_bits()).unwrap();
    ShapedRun {
        font:FontId(row.reply_font).at_size(f32::from_bits(row.reply_size)),
"""+s[s.index("        glyphs: Box::default()",i):]
    s=s[:s.index("    use exact_text_tables::Script::*;")]+"""    engine_k::te_joining(run.script as u32).unwrap()
}
pub fn hidden(c:char)->bool{engine_k::te_hidden(c as u32).unwrap()}
"""+s[s.index("#[derive(Clone, Copy, Debug, Default)]"):]
    i=s.index("        let (Some(b), Some(c)) =")
    s=s[:i]+(adapter/"safe.rs").read_text()+s[s.index("#[derive(Clone, Debug, PartialEq)]\npub struct CachedRun",i):]
    i=s.index("    pub fn new(run: Run, shaped:")
    s=s[:i]+(adapter/"cache.rs").read_text()+s[s.index("    pub fn on_line(",i):]
    i=s.index("        let whole = joining ==")
    p.write_text(s[:i]+(adapter/"line.rs").read_text()+s[s.index("pub(crate) enum LineSource",i):])

mutations=[
    ("box_parent","job.active=box.parent","job.active=0xffffffff"),
    ("edge_split","split=split or first.split!=0","split=first.split!=0"),
    ("box_boundary","box.boundaries|2","box.boundaries|1"),
    ("context","contexts[i]=job.active","contexts[i]=0"),
    ("metric","a.weight!=b.weight","a.weight==b.weight"),
    ("special","or te_cell_is_tab(packed)","or false"),
    ("bidi_carry","row.level=job.level","row.level=0"),
    ("fallback_order","face.start!=job.consumed","face.start==job.consumed"),
    ("fallback_splits","if not te_itemize_contains(points:, byte: origin+end)","if te_itemize_contains(points:, byte: origin+end)"),
    ("stitch","prev.script==job.script","prev.script!=job.script"),
    ("fallback_limit","job.limit=4096","job.limit=4097"),
    ("checkpoint","work.scheduled!=0: return pending","work.scheduled==0: return pending"),
    ("range","job.start>job.end","job.start>=job.end"),
    ("substitute","job.attempt==0 and","job.attempt==1 and"),
    ("glyph_order","byte>job.previous","byte<job.previous"),
    ("glyph_finite","te_itemize_finite(glyph.x)","te_itemize_finite(glyph.y)"),
    ("soft_hyphen","cp=0x2010","cp=0x2011"),
    ("project","source<job.last","source<=job.last"),
    ("ticket","job.attempt!=attempt","job.attempt==attempt"),
    ("ellipsis","x: 0x2026","x: 0x2027"),
    ("equal","left.x!=right.x","left.x==right.x"),
    ("strict","cluster<=previous","cluster<previous"),
    ("reverse","job.index-=1","job.index=0"),
    ("normalize","if not sorted:","if sorted:"),
    ("cut","left=byte>=job.key","left=byte>job.key"),
    ("predecessor","var left=byte<=job.key","var left=byte<job.key"),
    ("capability","(caps&3)==3","(caps&3)!=0"),
    ("advance","i32_to_f64(decoration)+","i32_to_f64(decoration)-"),
    ("commit","q[2]=end_byte","q[2]=i"),
    ("bracket","if k<q[1]: replacement","if k>q[1]: replacement"),
    ("joint","if allowed[b]==s:","if allowed[b]!=s:"),
    ("unwind","if top!=q[5]: return 0","if false: return 0"),
    ("page","q[6]=q[4]/256\n\t\t\tq[4]","q[6]=q[4]/255\n\t\t\tq[4]"),
    ("cell_limit","i>=t.len/4","i>t.len/4"),
    ("scalar_limit","width>limit","width>=limit"),
    ("bound","as_u64(bounds[m])<=","as_u64(bounds[m])<"),
    ("next","as_u64(next)<<32","as_u64(at+width)<<32"),
    ("join","s==TT_SC_Arabic","s==TT_SC_Latin"),
    ("hidden","c<=0x2069","c<0x2069"),
    ("safe","flags[i]==0","flags[i]!=0"),
    ("inline","if n<=64: return 2","if n<64: return 2"),
    ("capacity","(n-1)/64>=words.len","n/64>=words.len"),
    ("cache","if not hyphen and","if hyphen and"),
    ("whole","if whole: return 1","if whole: return 2"),
]

release_cases=True
