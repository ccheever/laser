from pathlib import Path
import struct
folder=Path(__file__).parent
support=["vendor/base/007/libm/integral.lsrk","vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk"]
probes={"advance":"lines/walk.rs","width":"lines/walk.rs"}
bypassed=["ASCII and multi-byte cell advancement","Regular and emergency candidate state, prefix rounding guard and exact tight width probe sequence"]
mutations=[]
def observe(engine):
    p=engine/"lines/walk.rs"
    s=p.read_text()
    manifest=engine.parent/"Cargo.toml"
    manifest.write_text(manifest.read_text()+'\n[dev-dependencies]\nlibm = "=0.2.16"\n')
    s=s.replace("        match classify_candidate(p, start, end, b, used, width, has_any, fits_line) {","""        let action=classify_candidate(p,start,end,b,used,width,has_any,fits_line);
        let tag=match action{CandidateAction::Skip=>0,CandidateAction::Stop=>1,CandidateAction::Push{emergency,stop,wrap_newline}=>2+4*emergency as u32+8*stop as u32+16*wrap_newline as u32};
        TE_ACTIONS.with_borrow_mut(|rows|rows.extend([tag,i as u32,end as u32,used.to_bits()as u32,(used.to_bits()>>32) as u32]));
        match action {""")
    a=s.index("        match self.measure_block(")
    b=s.index("\n    }",a)
    s=s[:a]+"        let measured="+s[a+8:b]+""";
        TE_PROBES.with_borrow_mut(|rows|{
            let (n,m)=measured.map_or((u32::MAX,0),|m|(m.line_count as u32,m.max_line_width.raw()));
            rows.extend([w.raw() as u32,n,m as u32]);
        });
        measured"""+s[b:]
    guard=s[s.index("                let scaled = used *"):s.index("                    && line_edge_safe(first_byte")]
    guard=guard[:guard.index("                #[cfg")]+guard[guard.index("                let rounded = libm"):guard.index("                let first_byte")]+guard[guard.index("                let ulp_safe ="):]
    guard=guard.replace("let ulp_safe = ","").replace("summary.","")
    p.write_text(s+"""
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
    path=engine/"lines/walk.rs"
    s=path.read_text()
    s=s[:s.index("    let cells = &flow.cells;")]+(folder/"adapter/advance.rs").read_text()+s[s.index("/// Zero-alloc"):]
    s=s[:s.index("    let mut first_reg =")]+"    let mut q=[0u64;12];\n    loop {\n"+s[s.index("        let raw_b = p.breaks[next]"):]
    s=s[:s.index("        let has_any =")]+(folder/"adapter/scan.rs").read_text()+s[s.index("\n#[inline]\nfn scan_summary("):]
    s=s[:s.index("                let scaled = used *")]+s[s.index("                let first_byte = self.flow.byte(first);",s.index("                let scaled = used *")):]
    s=s[:s.index("                let ulp_safe =")]+"""                let ulp_safe=engine_k::te_prefix_safe(used,width,first<fit_end,summary.choice_count==1,summary.has_earlier).unwrap()
"""+s[s.index("                    && line_edge_safe(first_byte"):]
    path.write_text(s[:s.index("        if self.flow.cells.is_empty()",s.index("    pub fn tight_width_exact("))]+(folder/"adapter/solver.rs").read_text())

mutations=[
    ("multibyte","offset>=target","offset>target"),
    ("ascii","target<cells","target>cells"),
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
