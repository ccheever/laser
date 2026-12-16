def stage(crate):
    src=crate/"src"
    def take(name, first, last=None):
        s=(src/name).read_text()
        return s[s.index(first):s.index(last) if last else None]
    (src/"pool_body.rs").write_text(take("ffi/commands.rs","pub struct SharedPool","impl Context {"))
    (src/"state.rs").write_text(take("render.rs","fn rect("))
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
    (src/"encoder_body.rs").write_text(take("ffi/commands.rs","pub struct SharedPool","#[test]"))
    (src/"target_body.rs").write_text(take("ffi/borrowed.rs","pub(crate) struct Target","impl VulkanDevice {")+take("ffi/borrowed.rs","impl Target {","#[cfg(test)]"))
    mods=["use render::model; mod trace { pub use super::native::Seed; }\n"]
    for p in sorted(Path("oracle").glob("*.in")):
        (src/f"gv_{p.stem}.rs").write_text(p.read_text())
        mods.append(f'#[path="../src/gv_{p.stem}.rs"] mod {p.stem};\n')
    return "".join(mods)
