generated=True
def source(root):
    s=(root/"src/frame_executor.rs").read_text()
    def part(a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    return (part("const DEFAULT_PERIOD_NS", "/// How often")+part("const PRESENTATION_EXPIRY_NS","/// How long recovery")+
            part("fn secs_to_ns(", "impl FrameExecutor<MetalDevice>")+
            "impl Executor {"+part("    fn forecast_period_ns(", "/// Retires callbacks")+
            "impl FrameExecutor<MetalDevice> for Executor { type Binding=MetalFrameBinding;"+
            part("    fn wait(", "    fn updates(")+part("    fn expires(","    fn visible(")+
            part("    fn rate(", "    fn register(")+"}")
faults=[("delta>=1000000","delta>1000000"),("bits==0 or","bits==1 or"),
        ("999999999","1000000000"),("2050000000)\n\treturn","2050000001)\n\treturn"),
        ("deadline<=now","deadline<now"),("target<=now","target<now"),
        ("pending and not resizing","pending or not resizing"),("next<=now","next<now")]
faults += [("period<16666667","period<16666666")]
