from pathlib import Path
folder=Path(__file__).parent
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
    p.write_text(s[:s.index("    pub fn apply(")]+(folder/"adapter/source.rs").read_text())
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
    s=s.replace("text.replace_range(edit.range.clone(), &edit.new_text);", """
        let mut bytes=vec![0;text.len()-edit.range.len()+edit.new_text.len()];
        assert!(engine_k::te_edit_replace(text.as_bytes(),edit.new_text.as_bytes(),edit.range.start.try_into().unwrap(),edit.range.end.try_into().unwrap(),&mut bytes).unwrap());
        *text=String::from_utf8(bytes).unwrap();""")
    p.write_text(s)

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
 ("style","state[2]=rows[parent*4+2]","state[2]=0"),
 ("suffix","if b<=stop: return false","if b<stop: return false"),
 ("marker","if tag!=0: dst","if tag==0: dst"),
 ("capacity","dst.len/4<2*n+1","dst.len/4<=2*n+1"),
 ("close","start>0 and tag==2","start>0 and tag==1"),
 ("open","end<size and tag!=2","end<size and tag==2"),
]
