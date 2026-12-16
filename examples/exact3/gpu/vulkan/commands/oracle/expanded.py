def stage(crate):
    src=crate/"src"
    def take(name, first, last=None):
        s=(src/name).read_text()
        return s[s.index(first):s.index(last) if last else None]
    (src/"legacy_lookup.rs").write_text(
        take("ffi/transient.rs","pub(crate) struct TransientImage","impl Context {")+
        "impl Passes { fn pass(&mut self,key:u64)->Result<u64,()>{\n"+
        take("legacy.rs","        if let Some((key, pass))","        let pass = key.make(cx)?;")+
        "Err(())} fn framebuffer(&mut self,key:u64)->Result<u64,()>{\n"+
        take("legacy.rs","        let cached = match self.live.framebuffers","        let info = vk::FramebufferCreateInfo")+
        "cached.map(|fb|fb.0.raw).ok_or(())}}\n")
    (src/"minimums.rs").write_text("impl Snapshot {fn check(&self,index:u32,view:&Self)->Result<(),String>{\n"+
        take("preflight.rs","        for (&(group, slot), &minimum)","        self.sampling(pipeline, view)?;")+"Ok(())}}\n")
    (src/"handoff.rs").write_text(take("transfer.rs","#[derive(Default)]","impl Transfers {")+
        take("timestamps.rs","pub(super) const MAX_TIMESTAMP_PASSES","    pub(super) fn finish(")+"}\n")
    (src/"pool_body.rs").write_text(take("ffi/commands.rs","pub struct SharedPool","impl Context {"))
    (src/"state.rs").write_text(take("render.rs","fn rect("))
    (src/"mip_size.rs").write_text("impl View {"+take("resources.rs","    pub fn mip_size(","pub(super) struct Sampler"))
    (src/"pass_body.rs").write_text(take("render.rs","pub(super) fn pass(","/// What a draw reads")+take("../tests/support/tests.rs","pub(super) fn clear(","fn check_clear"))
    (src/"scope_flags.rs").write_text(take("hazards.rs","pub(super) const SHADER_STAGES:","pub(super) const SAMPLED:")+take("hazards.rs","pub(super) const COLOR:","pub(super) const DEPTH:")+take("hazards.rs","pub(super) const DEPTH:").split(");",1)[0]+");")
    (src/"draw_body.rs").write_text("impl Encoder {\n"+take("ffi/copies.rs","    pub fn draw(","fn region2("))
    (src/"compute_ffi.rs").write_text(take("ffi/compute.rs","impl Context {"))
    (src/"compute_pass.rs").write_text(take("compute.rs","pub(super) fn pass("))
    (src/"compute_rows.rs").write_text(Path("oracle/compute_rows.rs").read_text())
    (src/"classify_body.rs").write_text(take("encode.rs","pub(super) enum Work","/// Returns a valid 16-byte"))
    (src/"fields.rs").write_text(Path("oracle/encode.rs").read_text().split("pub(super) fn classify")[0])
    run=take("encode.rs","    fn write_run(","fn copy(")
    run=run[:run.index("            #[cfg(test)]")]+run[run.index("            for (k, piece)"): ]
    (src/"upload_body.rs").write_text(take("encode.rs","const COPY_REGIONS","pub(super) struct Recording")+"impl Recorder {\n"+run)
    (src/"borrowed_body.rs").write_text(take("ffi/borrowed.rs","pub(crate) struct Target","impl Target {")+
        take("ffi/borrowed/tests.rs","fn source()","#[test]"))
    (src/"native_calls.rs").write_text(take("ffi/encode.rs","impl Encoder {","    pub fn viewport")+
        take("ffi/encode.rs","    pub fn bind_vertex")+
        take("ffi/copies.rs","impl Encoder {","    pub fn draw(")+"}\n"+take("ffi/copies.rs","fn region2"))
    (src/"graphics_calls.rs").write_text(take("ffi/encode.rs","impl Encoder {"))
    (src/"transfer_calls.rs").write_text(take("ffi/copies.rs","impl Encoder {","    pub fn draw(")+"}\n"+take("ffi/copies.rs","fn region2"))
    (src/"encoder_body.rs").write_text(take("ffi/commands.rs","pub struct SharedPool","#[test]"))
    (src/"reap.rs").write_text("impl Queue {\n"+take("lib.rs","    fn reap(","    fn complete_front(")+"}\n")
    (src/"target_body.rs").write_text(take("ffi/borrowed.rs","pub(crate) struct Target","impl VulkanDevice {")+take("ffi/borrowed.rs","impl Target {","#[cfg(test)]"))
    (src/"range.rs").write_text(take("resources.rs","impl Texture {","    pub fn new(cx: &Rc<ffi::Context>, desc: &TextureDesc")+"}\n")
    extent=take("resources.rs","pub(super) fn extent(","pub(super) struct View")
    clear=take("encode.rs","    fn zero_compressed_image(","    fn write_run(")
    region=take("encode.rs","fn copy(","#[derive(Debug, PartialEq, Eq)]")
    zero=take("encode.rs","pub(crate) fn zero_compressed_block","#[cfg(test)]\nmod compressed_zero")
    write=take("encode.rs","                    let align = texture.desc.format.bytes_per_block()","                    self.access.image(")
    write_call=take("encode.rs","                    encoder.write_image(","                    count.upload_bytes(len")
    (src/"images.rs").write_text(extent+region+zero+"impl Recorder {\n"+clear+"""
        fn write(&mut self,encoder:&ffi::Encoder,texture:&Texture,area:&Rect,bytes:&ByteRange,
            pitch:&u32,layer:&u32,mip:u32,frame:&Frame,belt:&mut Belt,count:&mut Counters)->Result<(),String>{
            let fail=|e:String|e;
    """+write+write_call+"Ok(())\n}\n}\n")
    run=take("encode.rs","pub(super) struct Recording","    /// Initializes every mip level").replace('#[cfg(feature = "borrowed-presentation")]',"")
    (src/"frame_body.rs").write_text(extent+region+run+"}\n")
    mods=["#[path=\"../src/convert.rs\"] mod convert; use render::model; mod trace { pub use super::native::Seed; }\n"]
    for p in sorted(Path("oracle").glob("*.in")):
        (src/f"gv_{p.stem}.rs").write_text(p.read_text())
        mods.append(f'#[path="../src/gv_{p.stem}.rs"] mod {p.stem};\n')
    return "".join(mods)
