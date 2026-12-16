from pathlib import Path


def change_walking(src, replace):
    """K decides every operation of a walk's call. Rust performs it."""
    path = src / "native/runs/walk.rs"
    text = replace(path.read_text(), "walk_on", Path(__file__).with_suffix(".rs").read_text())
    for old, new in [("    finishing: bool,\n}\n", "    turn: [u32; 2],\n}\n"),
                     ("            finishing: false,\n", "            turn: [0; 2],\n")]:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    old = "    let done = out.total() >= stop;\n"
    assert text.count(old) == 1
    text = text.replace(old, "    let done = crate::k::sw_walking_stopped(out.total(), stop, writer.output.len() as u32).unwrap();\n")
    path.write_text(text)
