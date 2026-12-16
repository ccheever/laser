generated=True
def source(root):
    r=(root/"src/resources.rs").read_text()
    s=(root/"src/indirect.rs").read_text()
    def part(a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    from pathlib import Path
    return ("mod batch {"+Path("oracle/batch.rs").read_text()+"impl PipelineDevice {"+r[r.index("    fn finish_pipelines("):r.index("fn sampler(")]+"}"+r[r.index("#[derive(Default)]"):r.index("pub(super) type Map")] +
            part("pub(super) const INDIRECT_ARGS_BYTES","const CLAMP_METALLIB")+
            "impl IndirectClamp {"+part("    pub fn acquire(", "    pub fn clear(")+"}"+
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
