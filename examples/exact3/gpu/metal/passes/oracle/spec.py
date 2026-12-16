def source(root):
    c,r=[(root/("src/"+n+".rs")).read_text() for n in ("compute","render")]
    def get(s,a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    code="fn threads(wx:u32,wy:u32,wz:u32,state:State)->(u64,bool){"+get(c,"let total = u64::from(wx)","        return Err(format!(")+"return (total,false)}(total,true)}"
    for s,kind in [(c,"Compute"),(r,"")]:
        pipeline=get(s,"if pipeline.is_some_and", "                let p = r.")
        group=get(s,"if last_group.replace(", "            Command::"+("DispatchWorkgroups" if kind else "SetVertexBuffer"))
        vertex=get(r,"let buf = &**r.buffer(h.index);","            Command::SetIndexBuffer")
        vertex=vertex.replace("vertices[slot] = Some(next);", "applied=1; vertices[slot] = Some(next);")
        code+=("fn trace"+kind+"(commands:&[Command],r:&Resources)->Vec<u64>{"+
               "let mut count=Count(0);let mut log=vec![];let mut pipeline=None;let mut last_group=None;let mut groups:[Option<&[(u32,Bound)]>;8]=[None;8];"+
               "let mut vertices:[Option<(&u32,usize,u64)>;16]=[None;16];let mut pipeline_dirty=true;let mut dirty_groups=0u8;let mut dirty_vertices=0u16;"+
               "for item in commands{let mut applied=0;count.0=0;for c in [item]{match c{Command::SetPipeline(h)=>{"+pipeline+
               "pipeline=Some((h.index,()"+(",()" if not kind else "")+"));applied=1;pipeline_dirty=true;}"+
               "Command::SetGroup(i,h)=>{"+group+
               ("Command::SetVertex(i,h,o,s)=>{"+vertex if not kind else "Command::SetVertex(..)=>unreachable!(),")+
               "Command::Flush=>{"+get(s,"if pipeline_dirty || dirty_groups", "                    "+("let s =" if kind else "for s in"))+
               "applied=1;pipeline_dirty=false;dirty_groups=0;dirty_vertices=0;}}}}"+
               "log.push(applied | (count.0<<1) | ((pipeline_dirty as u64)<<2) | ((dirty_groups as u64)<<3) | ((dirty_vertices as u64)<<11));}log}")
    from sizes import reference
    return code + reference(c,r)
faults=[("state[0]==key","state[0]!=key"),("state[1]==key and","state[1]==key or"),
        ("if same: return false","if same: return true"),("state[p]==offset","state[p]!=offset"),
        ("state[4]=0","state[4]=1"),("n<=limit","n<limit"),
        ("high<=0xffffffff","high<0xffffffff"),("low>>32","low>>31"),
        ("high<=0xffffffff","high<=0x100000000")]
batch=32
prelude=["\tvar cache: FixedArray[u64, 38]=fixed_new()", "\tcache[3]=1"]

prelude.append("\tvar stage: FixedArray[u64, 32]=fixed_new()")
faults += [("if action==0:", "if action==3:"),
           ("if action==1:", "if action==3:"),
           ("stage[slot]!=bytes", "stage[slot]==bytes"),
           ("stage[slot]=bytes", "stage[slot]=bytes&0xffffffff"),
           ("stage[31]!=0", "stage[31]==0"),
           ("stage[31]=1", "stage[31]=0")]
from sizes import check as ownership
