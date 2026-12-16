from pathlib import Path
import re
folder=Path(__file__).parent
support=["vendor/tables/"+p+".lsrk" for p in ("gen_bidi","gen_lb","gen_script","gen_grapheme","trie","bidi","lb","script")]
probes={"clusters":"shaping.rs","advance":"itemize.rs","scripts":"itemize.rs","safe":"shaping.rs"}
bypassed=["Cluster indexing, normalization, queries and glyph intervals","Inline edge advance","Script set intersection, bracket stack, commitment and unwind", "Fallback window selection and oversized grapheme refusal", "Joining and hidden characters, safe bit storage and line cache decision"]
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
    adapter=folder/"adapter"
    p=engine/"itemize.rs"
    s=p.read_text()
    s=s.replace("self.decoration.to_f64() + self.margin.to_f64()", "engine_k::te_inline_advance(self.decoration.raw(),self.margin.raw()).unwrap()")
    tags=re.findall(r'^const TT_SC_(\w+): u32=(\d+)',(folder.parents[1]/"vendor/tables/gen_script.lsrk").read_text(),re.M)
    assert [int(i) for _,i in tags]==list(range(179))
    values=", ".join("Script::"+name for name,i in tags)
    s=s[:s.index("/// The open brackets of a flow")]+(adapter/"scripts.rs").read_text().replace("VALUES",values)+s[s.index("fn same_metrics"):]
    i=s.index("    let mut cell_cursor = cells.start;")
    p.write_text(s[:i]+(adapter/"window.rs").read_text()+s[s.index("        if work.can_wait_for_shaping",i):])
    p=engine/"shaping.rs"
    s=p.read_text()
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
