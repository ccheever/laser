def stage(crate):
    src=crate/"src"
    def take(name, first, last=None):
        s=(src/name).read_text()
        return s[s.index(first):s.index(last) if last else None]
    (src/"pool_body.rs").write_text(take("ffi/commands.rs","pub struct SharedPool","impl Context {"))
    (src/"state.rs").write_text(take("render.rs","fn rect("))
    (src/"draw_body.rs").write_text("impl Encoder {\n"+take("ffi/copies.rs","    pub fn draw(","fn region2("))
    mods=["use render::model;\n"]
    for p in sorted(Path("oracle").glob("*.in")):
        (src/f"gv_{p.stem}.rs").write_text(p.read_text())
        mods.append(f'#[path="../src/gv_{p.stem}.rs"] mod {p.stem};\n')
    return "".join(mods)
