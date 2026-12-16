generated=True
def source(root):
    r=(root/"src/resources.rs").read_text()
    s=(root/"src/indirect.rs").read_text()
    def part(a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    from pathlib import Path
    dispatch=Path("oracle/dispatch.rs").read_text()
    body=part("    let mut max_indices:", "    debug_assert_eq!")
    observe="""
        let state=enc.take();
        let (tag,wide,src,value)=match c {
            Command::SetIndexBuffer(_,fmt,_,size)=>(16,matches!(fmt,IndexFormat::Uint32),0,*size),
            Command::DrawIndexedIndirect(h,offset)=>(22,false,h.index,*offset),
            _=>(0,false,0,0),
        };
        println!("gm_test_dispatch(cursor: {before}, limit: {old}, tag: {tag}, wide: {wide}, source: {src}, value: {value}, issued: {}, next: {k}, bound: {max_indices}, buffer: {}, offset: {}, dst: {}, maximum: {})",state.dispatched,state.source,state.offset,state.dst,state.limit);
    }
    """
    body=body.replace("match c {","let before=k; let old=max_indices; match c {")
    dispatch=dispatch.replace("// INSERT LOOP",body[:body.rindex("}")]+observe)
    dispatch=dispatch.replace("    pub fn run()",part("#[repr(C)]","/// Prepared")+"    pub fn run()")
    lazy=Path("oracle/lazy.rs").read_text()+part("    pub fn pipeline(", "    pub fn acquire(").replace("ProtocolObject<dyn MTLDevice>","bool").replace("Obj<dyn MTLComputePipelineState>","u64")+"}}"
    def resource(a,b):
        i=r.index(a)
        return r[i:r.index(b,i)]
    stage=Path("oracle/stage.rs").read_text()
    before=resource("            if !pending.is_empty() &&", "            let r = Resources")
    stage=stage.replace("// BEFORE",before.replace("#[cfg(debug_assertions)]",""))
    stage=stage.replace("// BATCH",resource("const PIPELINE_BATCH", ";\n\nimpl StagedResources")+";")
    stage=stage.replace("/* FLUSH */", resource("failed || pending.len()", " {"))
    stage=stage.replace("/* MASK */", resource("t.write_mask.reverse_bits()", ") as usize"))
    stage=stage.replace("/* DEPTH */", resource("s.write ||", ")"))
    stage=stage.replace("// SORT",resource("list.sort_unstable_by_key", ";")+";")
    rows=Path("oracle/rows.rs").read_text()
    views=r.split("Object::View(ViewData {")[1:]
    for typ,v in zip(["FULL","MIP"],views):
        rows=rows.replace("// "+typ,"Object::View(ViewData {"+v[:v.index("})")+2])
    rows=rows.replace("// BOUND",resource("BindingResource::Buffer(h, off", "                            };"))
    return (rows+stage+dispatch+lazy+"mod batch {"+Path("oracle/batch.rs").read_text()+"impl PipelineDevice {"+r[r.index("    fn finish_pipelines("):r.index("fn sampler(")]+"}"+r[r.index("#[derive(Default)]"):r.index("pub(super) type Map")] +
            part("pub(super) const INDIRECT_ARGS_BYTES","const CLAMP_METALLIB")+
            "impl IndirectClamp {"+part("    pub fn acquire(", "    #[cfg(debug_assertions)]")+"}"+
            part("fn index_bytes(","/// Scans")+
            "fn limit(format:&IndexFormat,size:&u64)->u32 { let max_indices;"+
            part("max_indices = (*size", "            }")+"max_indices}"+
            "fn reserve(device:&mut Device, transfers:&mut Transfers, draw_count:usize)->Result<Option<(usize,usize,usize)>,String>{"+
            part("    if draw_count == 0","    let pipeline = device")+"Ok(Some((buf_index,base_offset,draw_count)))}")
faults=[("h>>59","h>>58"),("0..<data.len","0..<data.len-1"),
        ("lengths[i]>=n","lengths[i]>n"),("bytes>lengths[smallest]","bytes>=lengths[smallest]"),
        ("bytes<=capacity-cursor","bytes<capacity-cursor"),("stride=4","stride=3")]
flags=["-C","overflow-checks=yes"]
faults += [("bytes>0xfffffffffffff000","bytes>=0xfffffffffffff000"),("reply[1]=0","reply[2]=0")]

faults += [("count>1 and not loaded","count>1 or not loaded"),("key<s[4]","key>s[4]"),("s[3]<s[2]","s[3]>s[2]")]
faults.append(("tags[i]==22","tags[i]==16"))
faults += [("pool[slot]=pool[last]", "pool[slot]=0"),("pool[count]=bytes","pool[count]=0"),
           ("pool[3]=0","pool[3]=1"),("if pool[4]!=0", "if pool[4]==0"),
           ("if tag!=22", "if tag!=16"),("pass[4]=pass[0]","pass[4]=pass[1]")]
faults += [("kind!=8 and kind!=4","kind!=8 or kind!=4"), ("or kind==3","or kind==2"),
           ("count==8","count==7"),("keys[at]<=keys[i]","keys[at]>=keys[i]"),
           ("mask&4","mask&2"),("compare!=7","compare==7"),("tag>=10","tag>10"),
           ("values[3]=mip+1","values[3]=mip"),("address!=0","address==0")]
faults += [("request.operation=1798","request.operation=1799"),("reply.ticket!=request.ticket","reply.ticket==request.ticket"),
           ("view.transient=(usage>>4)","view.transient=(usage>>3)"),("row.native=0","row.native=1"),
           ("row.data=slot","row.data=0"),("row.index!=as_u32","row.index==as_u32"),
           ("item.length=size","item.length=0"),("row.depth=row.state","row.depth=0")]
