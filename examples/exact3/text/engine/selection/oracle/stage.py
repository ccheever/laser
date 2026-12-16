from pathlib import Path
import struct
folder=Path(__file__).parent
support=["shared.lsrk","shared/flow.lsrk","vendor/base/007/text.lsrk","flow/whitespace.lsrk","vendor/base/007/libm/integral.lsrk","vendor/base/007/libm/remainder.lsrk","vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk"]
probes={"offers":"lines.rs","choices":"lines/balance.rs","hyphens":"lines/hyphen.rs"}
bypassed=["Paragraph direction, tab advance, candidate action, settled width with edge and discretionary contributions","Balance admission, forced prefixes and choice validation","Soft hyphen scan, visibility, hidden piece, selection extension and displacement"]
mutations=[]
def slots(engine):
    path=engine/"items.rs"
    path.write_text(path.read_text()+"""
impl Cell {
    pub(crate) fn selection_bits(self) -> u32 { self.ch_and_tag }
}
""")

def observe(engine):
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
    return dict(operation="tab rem_euclid",libm="0.2.16",inputs=count,different=changed,max_output_ulp=maximum)
def stage(engine):
    slots(engine)
    adapter=folder/"adapter"
    def edit(name,a,b,source,anchor=""):
        p=engine/(name+".rs")
        s=p.read_text()
        i=s.index(a,s.index(anchor))
        p.write_text(s[:i]+source+s[s.index(b,i):])
    edit("lines","        if self.flow.cells.is_empty()", "\n    }", """        let i = self.flow.index(line.bytes.start);
        if engine_k::te_line_direction(i.try_into().unwrap(),self.flow.cells.len().try_into().unwrap(),
            self.base_at(i) as u32,self.settings.direction==Direction::Rtl).unwrap() {
            Direction::Rtl
        } else { Direction::Ltr }""", "pub fn line_direction")
    edit("lines","        let at = unit(x,", "    }\n}", "        engine_k::te_tab_advance(x,self.interval,self.minimum).unwrap()\n","impl TabStop")
    edit("lines","    if !fits_line && has_any","}\n\nimpl Measure",(adapter/"candidate.rs").read_text())
    edit("lines","        let edges = edge_prefix","    }\n}",(adapter/"offer.rs").read_text())
    edit("lines/balance","                    if p.allowed(&b)", "                }\n                self.breaks_read", """                    let greedy=b.kind==BreakKind::Emergency&&self.greedy.binary_search_by_key(&b.byte(),|line|line.bytes.end).is_ok();
                    let code=engine_k::te_balance_kind(b.kind as u32,p.allowed(&b),greedy).unwrap();
                    if code!=0 {
                        self.candidates.push(b);
                        self.forced.push(self.forced.last().unwrap()+(code-1)as usize);
                    }
""")
    edit("lines/balance","                chosen.len() ==", '                "invalid balanced', """                engine_k::te_balanced(&chosen.iter().map(|&i|i as u64).collect::<Vec<_>>(),self.greedy.len()as u64,candidates.len()as u64).unwrap(),
""")
    edit("lines/hyphen","    let style = flow.style(cell);","\n}",(adapter/"following.rs").read_text())
    edit("lines/hyphen","    p.spaced_hyphen(start, end)", "\n}", """    let target=p.spaced_hyphen(start,end).map(|h|h.cell as u32);
    engine_k::te_hidden_piece(cell as u32, target.unwrap_or(u32::MAX),
        p.styles[p.flow.style(cell)].white_space as u32,
        p.bidi.level(cell.wrapping_sub(1)).unwrap_or(255) as u32,
        p.bidi.level(cell+1).unwrap_or(255) as u32).unwrap()""")
    edit("lines/hyphen","        let space = self.cell + 1;", "\n    }",(adapter/"extension.rs").read_text())
    edit("lines/hyphen","        match self {","    }\n}", "        engine_k::te_shows(self as u32,through_spaces,available).unwrap()\n","impl Following")
    edit("lines/hyphen","    cell + 1 < end", "\n}", """    let more=cell+1<end;
    let extra=if more{p.prefix[end]-p.prefix[cell+1]}else{0.};
    engine_k::te_displace(more,more&&p.flow.opens_inline_at(p.flow.byte(end)),word,extra,available).unwrap()""","fn decoration_displaces")

mutations=[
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
 ("kept","blank and mode==5","blank and mode==4"),
 ("joined","s.level==level","s.level!=level"),
 ("outside","if te_slot_outside(row):","if not te_slot_outside(row):"),
 ("piece","before==after","before!=after"),
 ("gap","level!=255 and (level&1)!=0","level!=255 and (level&1)==0"),
 ("advance","if base==1: advance","if base==0: advance"),
 ("displace","word+extra","word-extra"),
]
