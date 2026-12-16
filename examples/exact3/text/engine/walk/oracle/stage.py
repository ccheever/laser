from pathlib import Path
import struct
import runpy
import os
folder=Path(__file__).parent
support=["vendor/base/007/libm/integral.lsrk","vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk",
         "vendor/base/007/libm/remainder.lsrk", "shared.lsrk", "shared/flow.lsrk",
         ]
support_root = Path(os.environ["WALK_SUPPORT"]).parent if "WALK_SUPPORT" in os.environ else folder.parents[1]
dependencies = ("prepare", "paint", "selection")
for group in dependencies:
    for name in (support_root/group/"join.txt").read_text().splitlines():
        if name and not name.startswith("#"):
            support.append(group+"/"+name)
arena_support = ["shared/"+name+".lsrk" for name in ("visitor","columns","breaks","prepared_refs")]
probes={"driver":"lines/walk.rs","advance":"lines/walk.rs","width":"lines/walk.rs"}
bypassed=["ASCII and multi-byte cell advancement","Scan, prefix edges and extents, exact and fast single lines, refit polling, publication, block metrics and tight widths"]
mutations=[]
def observe(engine):
    p=engine/"lines/walk.rs"
    s=p.read_text()
    manifest=engine.parent/"Cargo.toml"
    manifest.write_text(manifest.read_text()+'\n[dev-dependencies]\nlibm = "=0.2.16"\n')
    s=s.replace("        match classify_candidate(p, start, end, b, used, width, has_any, fits_line) {","""        let action=classify_candidate(p,start,end,b,used,width,has_any,fits_line);
        let tag=match action{CandidateAction::Skip=>0,CandidateAction::Stop=>1,CandidateAction::Push{emergency,stop,wrap_newline}=>2+4*emergency as u32+8*stop as u32+16*wrap_newline as u32};
        TE_ACTIONS.with_borrow_mut(|rows|rows.extend([tag,u32::try_from(i).unwrap(),u32::try_from(end).unwrap(),used.to_bits()as u32,(used.to_bits()>>32) as u32]));
        match action {""")
    a=s.index("        match self.measure_block(")
    b=s.index("\n    }",a)
    s=s[:a]+"        let measured="+s[a+8:b]+""";
        TE_PROBES.with_borrow_mut(|rows|{
            let (n,m)=measured.map_or((u32::MAX,0),|m|(u32::try_from(m.line_count).unwrap(),m.max_line_width.raw()));
            rows.extend([w.raw() as u32,n,m as u32]);
        });
        measured"""+s[b:]
    guard=s[s.index("                let scaled = used *"):s.index("                    && line_edge_safe(first_byte")]
    guard=guard[:guard.index("                #[cfg")]+guard[guard.index("                let rounded = libm"):guard.index("                let first_byte")]+guard[guard.index("                let ulp_safe ="):]
    guard=guard.replace("let ulp_safe = ","").replace("summary.","")
    p.with_name("replies.bin").write_bytes((folder/"vectors/replies.bin").read_bytes())
    p.write_text(s+(folder/"tape.rs").read_text()+"""
std::thread_local! {
    static TE_ACTIONS:std::cell::RefCell<Vec<u32>>=Default::default();
    static TE_PROBES:std::cell::RefCell<Vec<u32>>=Default::default();
}
fn te_ulp(used:f64,width:f64,first:usize,fit_end:usize,choice_count:usize,has_earlier:bool)->bool{
"""+guard+"}\n")

def platform_error(base):
    data=(base/"width.bin").read_bytes()
    pos=count=changed=maximum=0
    while pos<len(data):
        size=4*struct.unpack_from("<I",data,pos)[0]
        pos+=4
        if struct.unpack_from("<I",data,pos)[0]==2:
            count+=1
            a,b=struct.unpack_from("<2Q",data,pos+size-16)
            changed+=int(a!=b)
            maximum=max(maximum,abs(a-b))
        pos+=size
    assert pos==len(data) and count>0
    return dict(operation="prefix round",libm="0.2.16",inputs=count,different=changed,max_output_ulp=maximum)

def stage(engine):
    # The lead's joint stage has already installed these producers.
    if "engine_k::te_filter_break" not in (engine/"lines/prepared.rs").read_text():
        for group in dependencies:
            runpy.run_path(str(folder.parents[1]/group/"oracle/stage.py"))["stage"](engine)
    stage_walk(engine)

def stage_walk(engine):
    from run import run, scratch
    import json
    api=runpy.run_path(str(folder/"owner.py"))
    proof=api["build"](run,support)
    api["link"](run)
    build=engine.parent/"build.rs"
    if not build.exists():
        build.write_text('fn main(){println!("cargo:rustc-link-search=crate={}",env!("TMPDIR"));}\n')
    (scratch/"walk_owner.json").write_text(json.dumps(proof))
    # Only widen visibility in scratch to convert compact Cell fields at
    # the producer boundary. The shared flow and paint adapters stay intact.
    cells=engine/"items.rs"
    cells.write_text(cells.read_text()+"""
impl Cell {
    pub(crate) fn walk_packed(self) -> u32 { self.ch_and_tag }
}
""")
    path=engine/"lines/walk.rs"
    s=path.read_text()
    head=s[:s.index("impl<T> WalkOutcome")]
    marker=s[s.index("/// Returned by"):s.index("struct ScanSummary")]
    advance=s[s.index("#[inline(always)]\npub(super) fn advance_cell"):s.index("    let cells = &flow.cells;")]
    path.write_text(head+marker+advance+(folder/"adapter/advance.rs").read_text()+(folder/"adapter/walk.rs").read_text())

mutations=[
    ("hint","r.a>j.first_byte and","r.a>=j.first_byte and"),
    ("offset","j.cell<=j.leading","j.cell<j.leading"),
    ("plain","(j.origin+(r.x-j.base))","(j.origin+(r.x+j.base))"),
    ("closing","j.width+LU_FIT_ALLOWANCE","j.width-LU_FIT_ALLOWANCE"),
    ("prefix","j.prefix=r.a","j.prefix=0"),
    ("exact","if not exact: j.estimated=1","if not exact: j.estimated=0"),
    ("wrap_line","j.cell-=1","j.cell-=0"),
    ("job","if j.shaper!=0: return TE_WALK_JOB","if j.shaper==0: return TE_WALK_JOB"),
    ("retry","r.a==1: return TE_WALK_POLL","r.a==0: return TE_WALK_POLL"),
    ("used","used.raw>limit.raw","used.raw<limit.raw"),
    ("height","lu_add(a: metrics.height","lu_sub(a: metrics.height"),
    ("edge","byte==first or byte==last","byte==first and byte==last"),
    ("tag","j.serial==r.serial","j.serial!=r.serial"),
    ("cancel","j.phase=4\n","j.phase=3\n"),
    ("multibyte","as_u64(offset)>=target","as_u64(offset)>target"),
    ("ascii","target<count","target>count"),
    ("earlier","q[5]<q[0]","q[5]>q[0]"),
    ("emergency","if q[4]==0:","if q[4]!=0:"),
    ("last","q[base+1]=as_u64(index)","q[base+1]=as_u64(end)"),
    ("count","q[base+4]+=1","q[base+4]+=2"),
    ("wrap","if (tag&16)!=0","if (tag&16)==0"),
    ("ulp","fraction>0.0000001","fraction>=0.0"),
    ("distance","distance>0.0000001","distance>=0.0"),
    ("precision","if q[2]<1: q[2]=1","if q[2]<1: q[2]=16"),
    ("clamp","if q[1]<0: q[1]=0","if q[1]<0: q[1]=1"),
    ("shaper","if lines<0:","if lines>0:"),
    ("single","if lines<=1 and","if lines<1 and"),
    ("pixel","q[5]=q[6]-64","q[5]=q[6]-63"),
    ("mid","gap/2","gap/3"),
    ("stop","if gap<=q[2]","if gap<q[2]"),
    ("accepted","lines<=q[3]","lines<q[3]"),
]
release_cases=True
