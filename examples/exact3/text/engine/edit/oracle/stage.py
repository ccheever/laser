from pathlib import Path
folder=Path(__file__).parent
support=["shared.lsrk","shared/item_rows.lsrk","shared/source_pieces.lsrk","edit/pieces.lsrk"]
probes={"splice":"edit/source.rs","reflow":"edit.rs"}
bypassed=["Insertion edge depth and inherited style, source piece splice and window projection","Epoch and UTF-8 admission and replacement, checked shifts, reflow window growth and convergence interval"]
mutations=[]
release_cases=True

def observe(engine):
    p=engine/"edit/source.rs"
    s=p.read_text()
    for call in ["result.push(kind.clone(), start..end, p.style);","result.push_text(&source[a..b], a - range.start, p.style)"]:
        assert s.count(call)==1
        args="start,end" if "kind" in call else "a-range.start,b-range.start"
        s=s.replace(call,"let (lo,hi)=("+args+"); TE_WINDOW.with_borrow_mut(|v|v.extend([p.style as u32,lo as u32,hi as u32]));\n                "+call)
    p.write_text(s+"\nstd::thread_local! {static TE_WINDOW:std::cell::RefCell<Vec<u32>>=Default::default();}\n")
    p=engine/"edit.rs"
    s=p.read_text()
    s=driver_trace(s)
    initial=s[s.index("        let mut window = if rebuild"):s.index("        // A partial preparation window")]
    grow=s[s.index("                window = (begin +"):s.index("                continue;",s.index("                window = (begin +"))]
    inside=s[s.index("                if j <= begin"):s.index("                let Some(old)")]
    p.write_text(s+"""
fn te_span(begin:usize,suffix:usize,n:usize,rebuild:bool,grow:bool)->usize{
"""+initial+"if grow{"+grow+"} window}\nfn te_inside(begin:usize,window:usize,j:usize)->bool{"+inside.replace("continue;","return false;")+"true}\n")

def stage(engine):
    p=engine/"edit/source.rs"
    s=p.read_text()
    owners()
    layout = engine.parents[2]/"layout/api/src/percentage.rs"
    with layout.open("a") as out:
        out.write("\n"+(folder/"adapter/percentage.rs").read_text())
    build=engine.parent/"build.rs"
    if not build.exists():
        build.write_text('fn main(){println!("cargo:rustc-link-search=crate={}",env!("TMPDIR"));}\n')
    codec=(folder.parents[1]/"flow/oracle/adapter/collector.rs").read_text()
    p.write_text((folder/"adapter/source.rs").read_text()+"\n"+codec[codec.index("use exact_layout::{AuthoredPercentage"):].replace("fn encode_alignment(", "pub(super) fn encode_alignment(").replace("fn decode_alignment(", "pub(super) fn decode_alignment("))
    p=engine/"linebreak.rs"
    if "inner: k::TeBreakState" in p.read_text():
        pack="""pub(crate) fn te_edit_pack(s:BreakState)->[u32;3]{
    let mut row=[0;3];
    assert!(engine_k::te_lb_write(&s.inner,&mut row,0).unwrap());
    row
}
pub(crate) fn te_edit_unpack(v:&[u32])->BreakState{
    BreakState::from(engine_k::te_lb_restore(v[0],v[1],v[2]).unwrap())
}
"""
    else:
        raw=(folder.parents[1]/"bidi/oracle/adapter/history.rs").read_text()
        pack=raw.replace("fn pack(","pub(crate) fn te_edit_pack(").replace("fn unpack(","pub(crate) fn te_edit_unpack(").replace("LB[","TE_EDIT_LB[").replace("LB.","TE_EDIT_LB.").replace("const LB:","const TE_EDIT_LB:")
    p.write_text(p.read_text()+"\n"+pack)
    p=engine/"edit.rs"
    s=p.read_text()
    headers=s[:s.index("impl Restart {")].replace("next_script: UcdScript,","next_script: u32,")
    headers=headers.replace("use exact_text_tables::{bidi_class, script, BidiClass, Script as UcdScript};","")
    headers=headers.replace("    shaping,","")
    projection=(folder/"adapter/place.rs").read_text()
    callbacks=s[s.index("struct CountShapes"):].replace("calls: usize,", "session:Rc<RefCell<te_edit_cache::host::Session>>,").replace("self.calls += 1;\n        self.inner.shape(req)", """
        let id=self.session.borrow_mut().request(0).unwrap();
        assert_ne!(id,u32::MAX);
        let reply=self.inner.shape(req);
        assert!(self.session.borrow_mut().reply(0,id,true).unwrap());
        reply""")
    p.write_text(headers+(folder/"adapter/profile.rs").read_text()+projection+
                 (folder/"adapter/cache.rs").read_text()+callbacks)

mutations=[
 ("replace","dst[start+i]=insert[i]","dst[start+i]=0"),
 ("epoch","if incoming<=current","if incoming<current"),
 ("reversed","if start>end or not te_edit_edge","if start==end or not te_edit_edge"),
 ("boundary","return (text[as_u32(pos)]&192)!=128","return (text[as_u32(pos)]&192)==128"),
 ("underflow","if shifted>n","if shifted<n"),
 ("overflow","if shifted<n","if shifted>n"),
 ("lookahead","return at+3","return at+2"),
 ("growth","return at+(at-begin)","return at"),
 ("inside","return j>begin and j<window","return j>=begin and j<window"),
 ("split","if depth>best","if depth>=best"),
 ("left","return a<start","return a<=start"),
 ("style","if run.first<n: style=run.style","if run.first<n: style=0"),
 ("suffix","if b<=stop: return false","if b<stop: return false"),
 ("marker","if side==0 or not te_edit_marker(tag)","if side==0 or te_edit_marker(tag)"),
 ("capacity","if pair.len<2","if pair.len<=2"),
 ("close","start>0 and tag==2","start>0 and tag==1"),
 ("open","end<size and tag!=2","end<size and tag==2"),
]

def owners():
    import json, runpy
    from run import run, scratch, here
    from groups import fragment, members
    build = runpy.run_path(str(here/"bidi/oracle/build.py"))["build"]
    def body(tag):
        file=tag+"_owner.lsrk"
        (scratch/file).write_text(fragment(folder.parent/file))
        return scratch/file
    paths = [here/"vendor/layout/shared.lsrk"] + [here/p for p in support if p not in profile_support+driver_support] + members("edit")
    source = "\n".join(fragment(p) for p in paths)
    counts = build(run,scratch,source,"te_edit_source","TeEditSource",body("source"))
    unit="\n".join(fragment(here/p) for p in ["shared.lsrk",*profile_support,"shared/safety.lsrk"])
    profile=build(run,scratch,unit,"te_edit_profile","TeEditProfile",body("profile"))
    unit="\n".join(fragment(here/p) for p in ["vendor/layout/shared.lsrk","shared.lsrk","edit/edit.lsrk",*driver_support,"shared/shape_wait.lsrk"])
    cache=build(run,scratch,unit,"te_edit_cache","TeEditCache",body("cache"))
    (scratch/"edit_owner.json").write_text(json.dumps(dict(source=counts,profile=profile,cache=cache)))
mutations += [
    ("empty","if kind==3: return 0","if kind==3: return 1"),
    ("equal","and text.eq_at(start,flat)","and not text.eq_at(start,flat)"),
    ("atom","dst[7]=as_u32(atom.width)","dst[7]=as_u32(atom.height)"),
    ("order","dst[4]=p.payload","dst[4]=0"),
]

profile_support = (["edit/index.lsrk"] + ["vendor/tables/"+n+".lsrk" for n in ("gen_bidi","gen_lb","gen_grapheme","gen_script","trie","bidi","script")]
    + ["shared/"+n+".lsrk" for n in ("flow","columns","levels","runs","breaks")]
    + ["itemize/shaping.lsrk","edit/profile.lsrk"])
support += profile_support
probes["profile"]="edit.rs"


driver_support=["vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk",
    "shared/cache_rows.lsrk","shared/prepared_refs.lsrk","edit/index.lsrk","edit/driver.lsrk","edit/storage.lsrk","shared/placements.lsrk","edit/placement.lsrk"]
support+=[p for p in driver_support if p not in profile_support]
bypassed+=["Restart search and joining run expansion","Window choice, cache retention, retry, convergence, metrics and release"]

probes["driver"]="edit.rs"
def driver_trace(s):
    hooks=[
        ("        let mut next = staged.then", "begin as u32,source as u32,flat as u32,block.raw()as u32,staged as u32,rebuild as u32"),
        ("            let slice = &text[source..limit];","0,window as u32,limit as u32"),
        ("                next_lines.push(line);","1,line.source.start as u32,line.source.end as u32"),
        ("            metrics.runs_reshaped += counted.calls;","2,convergence.map_or(n,|c|c.0)as u32"),
    ]
    for line,words in hooks:
        assert s.count(line)==1
        s=s.replace(line,"TE_DRIVER.with_borrow_mut(|v|v.extend(["+words+"]));\n"+line)
    return s+"\nstd::thread_local! {static TE_DRIVER:std::cell::RefCell<Vec<u32>>=Default::default();}\n"
mutations += [
    ("window_limit","job.finish<=job.limit","job.finish>job.limit"),
    ("bands","job.bands!=0 and old.block!=block","job.bands==0 and old.block!=block"),
    ("retire","if code!=2: released.pop()","if code==2: released.pop()"),
    ("stale","if receipt.epoch<=state.epoch","if receipt.epoch<state.epoch"),
    ("edge","if left: pos=k-1","if left: pos=k"),
    ("ancestor","while l!=r:","while l==r and l!=r:"),
    ("storage","bytes[i]=text[i]","bytes[i]=0"),
]
mutations.append(("placement","if row.tag==0 or row.tag==3","if row.tag==0 and row.tag==3"))
bypassed.append("Line, selection, discretionary, atomic, text range and glyph placement")
