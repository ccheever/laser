from pathlib import Path
import runpy
folder=Path(__file__).parent
support=["shared.lsrk","shared/retirement.lsrk","shared/prepared_refs.lsrk","shared/shape_wait.lsrk","prepare/lifetime.lsrk"]
probes={"glyphs":"lines/prepare.rs","facts":"lines/prepare.rs","jobs":"lines/prepare.rs","views":"lines/prepared.rs","prep":"lines/prepare.rs","filters":"lines/prepared.rs"}
bypassed=["Run projection and glyph advance scatter","Header and safety flags, tab stops, space ranges, optional tables, hanging and joining decisions, offer and base reads","Outer poll budget, transitions and cancellation handoff","Checked break offset and read-only offer width changes","Paragraph separator and cut discovery, space and edge prefix accumulation, trim recurrence and retained byte estimate","Layout and intrinsic break filters, inline trim and trailing place scan"]
mutations=[]
def observe(engine):
    path=engine/"lines/prepare.rs"
    s=path.read_text()
    # Reuse the exact arithmetic expressions with the same grouping.
    block=s[s.index("            advances[i] += ew.0"):s.index("            if c.is_text() {",s.index("            advances[i] += ew.0"))]
    block=block[:block.index("                let removed =")]+block[block.index("                let previous = removed_edge_prefix"):]
    block+=s[s.index("                advances[i] += styles"):s.index("            if c.is_forced_break()",s.index("                advances[i] += styles"))]
    block="".join([block[:block.index("                advances[i] += styles")],"if text {\n",block[block.index("                advances[i] += styles"):]])
    block=block.replace("styles[c_style].letter_spacing.to_f64()","letter").replace("styles[c_style].word_spacing.to_f64()","word").replace("c.ch() == ' '","space")
    sep=s[s.index("            let mut offset = 0usize;"):s.index("        let style0 =")]
    sep=sep.replace("flow.text","text")
    facts=runpy.run_path(str(folder/"facts.py"))["lift"](s)
    path.write_text(s+facts+"""
#[cfg(test)]
fn te_measure(input:[f64;8],text:bool,space:bool,removed:bool)->[f64;4]{
let [base,l,r,letter,word,old,e,re]=input;
let ew=(l,r);let mut advances=[base];let i=0usize;
let mut edge_prefix=vec![e];let mut removed_edge_prefix=vec![re];
"""+block+"""
[advances[i],old+advances[i],edge_prefix[1],removed_edge_prefix[1]]
}
#[cfg(test)]
async fn te_parts(text:&str)->Vec<usize>{
let work=&mut crate::work::Work::default();let mut parts=vec![];let start=0;
if text.is_ascii(){
"""+sep+"parts}\n")

def stage(engine):
    adapter=folder/"adapter"
    path=engine/"lines/prepared.rs"
    s=path.read_text()
    def replace(a,b,new,anchor=""):
        nonlocal s
        i=s.index(a,s.index(anchor))
        s=s[:i]+new+s[s.index(b,i):]
    s=s.replace('u32::try_from(byte).expect','u32::try_from(engine_k::te_prepare_byte(byte as u64).unwrap()).expect')
    replace("        match filter {", "    }\n}", """        self.settings.width = LayoutUnit::from_raw(
            engine_k::te_prepare_width(self.settings.width.raw(), filter as u32).unwrap()
        );
""", "pub fn set_filter")
    replace("        let cells = &self.flow.cells;","    }\n\n    /// The first cell",(adapter/"place.rs").read_text(),"fn before_ending_places")
    replace("        match filter {","    }\n\n    /// Returns the first break",(adapter/"filter.rs").read_text(),"fn filter_break")
    replace("        while i < cells.len()", "        i\n", """        while i<cells.len(){
            let next=engine_k::te_trim_first(cells[i].ch() as u32,whitespace::collapses(self.styles[self.flow.style(i)].white_space),false,false,false,i as u32,(i+1)as u32).unwrap()as usize;
            if next==i{break}
            i=next;
        }
""","fn trim_start_at")
    replace("            if (matches!","        }\n        i\n","""            let next=engine_k::te_trim_last(c.ch()as u32,trailing as u32,c.is_forced_break(),false,false,false,false,false,i as u32,(i-1)as u32).unwrap()as usize;
            if next==i{break}
            i=next;
""","fn trim_end_at")
    path.write_text(s)
    path=engine/"lines/prepare.rs"
    s=path.read_text()
    s=s.replace("    task: Pin<Box<dyn", "    job: engine_k::TePreparation,\n    task: Option<Pin<Box<dyn").replace("LayoutRefusal>>>>,", "LayoutRefusal>>>>>,")
    s=s.replace("Ok(Self { task })", """Ok(Self {
            job: engine_k::TePreparation {phase: 0, cursor: 0, inputs: 0, scratch: 0},
            task: Some(task),
        })""")
    replace("        if !budget.charge(1)", "fn tab_space_run(", (adapter/"poll.rs").read_text())
    replace("                    if b < 0x20", "                        parts.push", """                    if engine_k::te_part_end(b as u32,offset+k+1==flow.text.len()).unwrap(){
""")
    replace("                let is_break =", "                    parts.push(i + ch", """                if engine_k::te_part_end(ch as u32,i+ch.len_utf8()==flow.text.len()).unwrap(){
""")
    replace("        if start < flow.text.len()", "        let style0", "")
    replace("            advances[i] += ew.0","            if c.is_text() {",(adapter/"prefix.rs").read_text())
    replace("                advances[i] += styles", "            if c.is_forced_break()", "            }\n")
    replace("            prefix.push(prefix[i]", "                if te !=","""            if !inline_trims {
                let te=engine_k::te_trim_last(c.ch()as u32,trailing as u32,c.is_forced_break(),c.is_empty_inline(),c.is_undecorated_empty(),c.is_empty_inline()&&!flow.source(i).is_empty(),c.is_empty_inline()&&flow.opening_decorations_at(c.byte()).last()==Some(false),ew!=(0.,0.),(i+1)as u32,trim_end[i]).unwrap();
""")
    replace("                let space =", "                if ts !=", """                let ts=engine_k::te_trim_first(c.ch()as u32,whitespace::collapses(styles[flow.style(i)].white_space),c.is_place(),settings.applies(PlaceRule::LeadingTrim),ew!=(0.,0.),i as u32,trim_start[i+1]).unwrap();
""","let mut trim_start_identity")
    begin=s.index("        let estimated_heap_bytes =")
    costs=s[begin:s.index("            .min(u32::MAX",begin)].splitlines()
    values=[costs[0].split(" = ")[1]]+[line.strip()[16:-1] for line in costs[1:]]
    assert all(line.strip().startswith(".saturating_add(") for line in costs[1:])
    replace("        let estimated_heap_bytes =", "        let core =", "        let estimated_heap_bytes=engine_k::te_retained(&[\n"+",\n".join("            ("+v+")as u64" for v in values)+"]).unwrap();\n")
    path.write_text(s)

    runpy.run_path(str(folder/"projections.py"))["stage"](engine)

mutations=[
("credit","if remaining==0:", "if remaining<=1:"),
("cancel","job.phase=5","job.phase=2"),
("byte_limit","byte>0xffffffff","byte>=0xffffffff"),
("minimum","if filter==2: return 0","if filter==2: return 1"),
("forced","if kind==1 or kind==3","if kind==1 or kind==2"),
("emergency","if anywhere or break_word","if anywhere and break_word"),
("trim_left","if not edges and","if edges and"),
("trim_right","if forced and not edges","if forced and edges"),
("place","if cp==32 or cp==9: return 2","if false: return 2"),
("last","return last or","return false or"),
("lower","cp>=28","cp>28"),
("row","row.len<8","row.len<=8"),
("letter","advance=advance+row[3]","advance=advance-row[3]"),
("word","if space: advance","if not space: advance"),
("prefix","row[6]+row[1]+row[2]","row[6]+edges"),
("removed","if removed: delta","if not removed: delta"),
("retained","costs[i]>0xffffffff-total","costs[i]>0xfffffffd-total"),
]
mutations.extend([
    ("inline_limit", "cells<=1024", "cells<1024"),
    ("tab_stop", "space*0.5", "space*0.25"),
    ("space_join", "prev_text and same_style", "prev_text and not same_style"),
    ("rare_calc", "words or calc", "words and calc"),
    ("uniform", "base>1 or", "base>0 or"),
    ("cursive", "if joining: return 1", "if joining: return 3"),
    ("emergency_check", "return (state&2)!=0", "return (state&1)!=0"),
    ("emergency_exact", "if kind==2: return state&1", "if kind==2: return 0"),
    ("offer_width", "TeLineOffer(width:, indent:, filter:)", "TeLineOffer(width: indent, indent:, filter:)"),
    ("base_limit", "if i>=as_u64(bases.len)", "if i>as_u64(bases.len)"),
    ("joining_run", "or cluster==byte", "or cluster!=byte"),
    ("hang", "not separated or not rule", "not separated and not rule"),
    ("ticket", "request.generation!=reply.generation", "request.generation==reply.generation"),
    ("release", "slot: view.core, owner:", "slot: view.core, owner: false"),
    ("queue", "if pages.len<=8", "if pages.len<8"),
])
mutations.extend([
    ("glyph_order","while i>target:", "while i>target+1:"),
    ("glyph_sum","advances[index]+advance", "advances[index]-advance"),
])
