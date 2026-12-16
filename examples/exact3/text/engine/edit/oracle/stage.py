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
    build=engine.parent/"build.rs"
    if not build.exists():
        build.write_text('fn main(){println!("cargo:rustc-link-search=crate={}",env!("TMPDIR"));}\n')
    p.write_text((folder/"adapter/source.rs").read_text())
    p=engine/"edit.rs"
    s=p.read_text()
    s=s[:s.index("    n.checked_add_signed(delta)")]+"""    let mut out=[0u64;1];
    assert!(engine_k::te_edit_shift(n as u64,delta as u64,&mut out).unwrap(),"mapped paragraph offset");
    out[0] as usize
"""+s[s.index("}\nfn shift_range"):]
    s=s[:s.index("        if edit.epoch <=")]+"""        match engine_k::te_edit_admit(self.text.as_bytes(),edit.range.start as u64,edit.range.end as u64,self.epoch.0,edit.epoch.0).unwrap(){
            0=>{},1=>return Err(EditError::StaleEpoch),2=>return Err(EditError::InvalidRange),_=>unreachable!()
        }
"""+s[s.index("        // A host may select any target"):]
    s=s.replace("if rebuild { n } else { (suffix + 3).min(n) }","engine_k::te_edit_span(begin as u64,suffix as u64,n as u64,rebuild,false).unwrap()as usize")
    s=s.replace("if j <= begin || j >= window {","if !engine_k::te_edit_inside(begin as u64,window as u64,j as u64).unwrap() {")
    s=s.replace("(begin + 2 * (window - begin)).min(n)","engine_k::te_edit_span(begin as u64,window as u64,n as u64,false,true).unwrap()as usize")
    s=s.replace("if let Some(styled) = &self.styled","if let Some(styled) = &mut self.styled")
    s=s[:s.index("        let mut next = staged.then")]+"""
        let mut candidate = String::new();
        let text = &mut candidate;
        let styled = &mut self.styled;
        if let Some(rich) = styled {rich.apply(&edit);}
        text.replace_range(edit.range.clone(), &edit.new_text);
"""+s[s.index("        let new_end ="):]
    s=s.replace("if let Some(styled) = &styled","if let Some(styled) = &mut *styled")
    s=s.replace(".map_err(EditError::Layout)?", """.map_err(|why|{
                    if let Some(rich)=styled {rich.finish(!staged);}
                    if !staged {self.text=std::mem::take(text);}
                    EditError::Layout(why)
                })?""")
    s=s[:s.index("        if let Some((text, styled)) = next")]+"""
        if let Some(rich)=styled {rich.finish(true);}
        self.text=candidate;
"""+s[s.index("        self.environment = revision;"):]
    s=s.replace("text.replace_range(edit.range.clone(), &edit.new_text);", """
        let mut bytes=vec![0;self.text.len()-edit.range.len()+edit.new_text.len()];
        assert!(engine_k::te_edit_replace(self.text.as_bytes(),edit.new_text.as_bytes(),edit.range.start.try_into().unwrap(),edit.range.end.try_into().unwrap(),&mut bytes).unwrap());
        *text=String::from_utf8(bytes).unwrap();""")
    p.write_text(profile_adapter(s))

mutations=[
 ("replace","dst[start+i]=insert[i]","dst[start+i]=0"),
 ("epoch","if incoming<=current","if incoming<current"),
 ("reversed","if start>end or not te_edit_edge","if start==end or not te_edit_edge"),
 ("boundary","&192)!=128","&192)==128"),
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
    paths = [here/p for p in support if p not in profile_support] + members("edit")
    source = "\n".join(fragment(p) for p in paths)
    counts = build(run,scratch,source,"te_edit_source","TeEditSource",folder.parent/"source_owner.lsrk")
    unit="\n".join(fragment(here/p) for p in ["shared.lsrk",*profile_support])
    profile=build(run,scratch,unit,"te_edit_profile","TeEditProfile",folder.parent/"profile_owner.lsrk")
    (scratch/"edit_owner.json").write_text(json.dumps(dict(source=counts,profile=profile)))
mutations += [
    ("empty","if kind==3: return 0","if kind==3: return 1"),
    ("equal","and text.eq_at(start,flat)","and not text.eq_at(start,flat)"),
    ("atom","dst[7]=as_u32(atom.width)","dst[7]=as_u32(atom.height)"),
    ("order","dst[4]=p.payload","dst[4]=0"),
]

profile_support = (["vendor/tables/"+n+".lsrk" for n in ("gen_bidi","gen_lb","gen_grapheme","gen_script","trie","bidi","script")]
    + ["shared/"+n+".lsrk" for n in ("flow","columns","levels","runs","breaks")]
    + ["itemize/shaping.lsrk","edit/profile.lsrk"])
support += profile_support
probes["profile"]="edit.rs"

def profile_adapter(s):
    s=s[:s.index("/// A strong successor")]+(folder/"adapter/profile.rs").read_text()+s[s.index("#[derive(Clone)]\nstruct CachedLine"):]
    s=s.replace("next_script: UcdScript,","next_script: u32,").replace("artifacts: Rc<Prepared>","artifacts: Rc<Artifact>")
    s=s.replace("let p = Rc::new(","let p = Artifact::new(")
    s=s[:s.index("        let base = p.flow.source_start")]+"""
        p.profile.borrow_mut().expand(0, l.source.start.try_into().unwrap(),
            c.local.start.try_into().unwrap(), byte.try_into().unwrap(),left).unwrap().try_into().unwrap()
    }
"""+s[s.index("    pub fn apply("):]
    return s
