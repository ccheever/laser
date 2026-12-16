"""Extract the two length comparisons and their upload conditions from the pin."""


def reference(compute, render):
    def piece(code, start, end):
        left = code.index(start)
        return code[left:code.index(end, left)]

    source = """
enum SizeInput { Buffer((), (), u64), Other }
struct Stage { sizes_buffer_slot: Option<u8> }
"""
    for name, code in (("compute", compute), ("render", render)):
        draw = name == "render"
        valid = "stage_sizes_valid[si]" if draw else "sizes_valid"
        reset = "stage_sizes_valid = [false; 2];" if draw else "sizes_valid = false;"
        init = "let mut stage_sizes_valid = [*valid; 2]; let si = 1;" if draw else "let mut sizes_valid = *valid;"
        first = code.index(reset, code.index("pipeline_dirty = true;", code.index("for c in commands")))
        reset = code[first:first+len(reset)]
        changed = piece(code, "let mut sizes_changed =", "for b in &s.bindings")
        bound = piece(code, "if let Bound::Buffer(", "ffi::bind(" if draw else "ffi::compute_bind(")
        vertex = piece(code, "if lengths[*slot as usize]", "ffi::bind_buffer(") if draw else ""
        upload = piece(code, "if let Some(slot) = s.sizes_buffer_slot", "ffi::sizes(" if draw else "ffi::compute_sizes(")
        mark = piece(code, valid+" = true;", "}")
        source += f"""
fn stock_{name}(lengths: &mut [u64; 31], valid: &mut bool, pipeline: bool,
                slot: u8, bytes: u64, kind: u32, available: bool) -> bool {{
    use SizeInput as Bound;
    {init}
    if pipeline {{ {reset} }}
    let s = Stage {{ sizes_buffer_slot: available.then_some(7) }};
    {changed}
    let bound = &if kind == 1 {{ Bound::Buffer((), (), bytes) }} else {{ Bound::Other }};
    {bound}
    if kind == 2 {{
        let slot = &slot;
        let size = bytes;
        {vertex}
    }}
    let mut issued = false;
    {upload}
        issued = true;
        {mark}
    }}
    *valid = {valid};
    issued
}}
"""
    return source


def prepare(work):
    from pathlib import Path
    import os
    src = Path(os.environ["RUST_TREE"]) / "gpu/metal/src"
    original = reference((src/"compute.rs").read_text(), (src/"render.rs").read_text())
    adapter = Path("oracle/adapter/sizes.rs").read_text()
    return 'mod gm_passes { include!("abi/gm_passes.rs"); }\n' + original + adapter


def probe(work, run):
    from pathlib import Path
    driver = work / "probe.rs"
    driver.write_text(prepare(work) + Path("oracle/probe.rs").read_text())
    run(["rustc", "--edition=2024", "-O", "-Awarnings", driver, "-L", work,
         "-lstatic=candidate", "-o", work/"probe"], "probe-build.log")
    visits, rejected = map(int, run([work/"probe"], "probe.log").split())
    assert visits == 196608 and rejected == 37
    return dict(stage_visits=visits, invalid_loans=rejected)


def check(work, laser, run):
    from sweep import verify
    return dict(**probe(work, run), sweep=verify())


if __name__ == "__main__":
    import os
    from pathlib import Path
    import subprocess

    def run(args, log):
        return subprocess.check_output(args, text=True)

    print(probe(Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "metal_passes", run))
