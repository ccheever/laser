def source(root):
    s=(root/"src/transfer.rs").read_text()
    def part(a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    return (part("const CHUNK:", "pub(super) struct Readback {")+
            "impl Transfers {"+part("    fn reserve(", "    pub fn encode(")+"}"+
            "fn runs(row:usize,bh:u32,rect:Rect,block_rows:usize)->Vec<[usize;5]>{let mut log=vec![];"+
            part("let pitch = row.next_multiple_of(256);", "                    let data = arena(")+
            part("let rows = (RUN / pitch).max(1);","                        let (buffer, offset)")+
            part("let y_off = (first * bh as usize)","                        ffi::TextureCopy {")+
            "log.push([pitch,count,pitch*count,y_off as usize,h_px as usize]);}log}")
faults=[("length<=capacity","length<capacity"),("free-used-1","free-used"),
        ("b[1]+3","b[1]+2"),("b[0]>=b[1]","b[0]>b[1]"),
        ("row+255","row+254"),("height-y: h=height-y","height-y: h=height")]
faults += [("plan[1]=0","plan[2]=0")]
