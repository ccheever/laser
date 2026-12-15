def source(root):
    s=(root/"src/lib.rs").read_text()
    def part(a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    v=(root/"src/frame_executor.rs").read_text()
    cadence=next(l for l in v.splitlines() if "const POLL_CADENCE_NS:" in l)
    return ("mod frame_executor {"+cadence+"}"+part("#[derive(Debug, Default)]\nstruct FrameScan", "struct InFlight")+
            "impl Device {"+part("    fn preflight(", "    fn run(")+
            part("    pub fn has_pending_work(","    pub(crate) fn has_pending_presentation")+
            "fn serial(&self)->Result<u64,String>{let fail=|s:String|s;"+
            part("            if self.lost {\n                return Err(fail(", "            let cmd = self")+"Ok(serial)}}")
faults=[("a>maxbuf: return 1","a>=maxbuf: return 1"),("c>2048","c>=2048"),
        ("a%256","a%255"),("a>8: return 4","a>=8: return 4"),
        ("if flag: s[5]=1","if not flag: s[5]=1"),("if flag: return 9","if not flag: return 9"),
        ("depth>=3","depth>3"),("now+4000000","now+4000001")]
