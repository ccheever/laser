"""Use the same algorithms with a retained K arena as the backing store.

Arena[u32] has no as_mut_slice. The owned entry lends whole arenas to
the index, interner and hash functions. The external offer stays a Slice.
No bodies are transcribed from the Rust checkout.
"""
from pathlib import Path


def source():
    fields = [Path("..", p) for p in ("shared.lsrk", "core/budget.lsrk",
                                     "core/pages.lsrk", "core/lib.lsrk")]
    fields += [Path(p) for p in ("vendor/base/text.lsrk", "paragraph.lsrk", "shaper.lsrk")]
    parts = [p.read_text() for p in fields]

    def owned(src):
        return src.replace("store: Slice[u32]", "store: Arena[u32]").replace(
            "tree: Slice[u32]", "tree: Arena[u32]")

    parts.append(owned(Path("index.lsrk").read_text()))
    parts.append(Path("lines.lsrk").read_text().replace("data: Slice[u32]", "data: Arena[u32]"))
    parts.append(owned(Path("intern.lsrk").read_text()))
    shape = Path("oracle/shape_abi.lsrk").read_text()
    parts.append(shape[:shape.index("fn la_text_input")])
    lines = Path("oracle/line_abi.lsrk").read_text()
    parts.append(lines[:lines.index("@export_abi")])
    parts.append(owned(lines[lines.index("fn la_text_lookup"):lines.index("fn la_text_line_glyph")]))
    parts.append(Path("oracle/owner.lsrk").read_text())
    # The ordinary exports live in the main archive.
    return "\n".join(parts).replace("@export_abi\n", "").replace("pub fn ", "fn ")


def build():
    from gate import OUT, LASER, run
    from hashlib import sha256
    code = source()
    path = OUT/"owned.lsrk"
    path.write_text(code)
    run(LASER, "build", path, "--owner", "LaTextStorage", "--release", "--lean",
        "--emit-abi", OUT, "--static-lib", OUT/"libowned.a")
    return sha256(code.encode()).hexdigest()
