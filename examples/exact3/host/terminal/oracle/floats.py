"""Run the five exported operations with floating inputs against pinned bodies."""
from pathlib import Path

def compare(crate, work, run):
    def part(module, start, end):
        s=(crate/"src"/(module+".rs")).read_text()
        i=s.index(start)
        return s[i:s.index(end,i)]

    constants="\n".join(line for line in (crate/"src/lib.rs").read_text().splitlines()
                        if line.startswith(("pub const COLUMN:", "pub const ROW:")))
    bodies=[constants,part("measure","pub fn columns(", "/// Display width"),
            part("paint","pub(crate) fn inner_content_rect(", "fn rgba_to_rgb"),
            part("paint","pub fn snap_rect(", "/// Paint document rows")]
    (work/"float_reference.inc").write_text("\n".join(bodies))
    scroll=part("host","let max_off = (content_h - ph).max(0.0);\n                    let desired", "if (next - cur)")
    (work/"float_scroll.inc").write_text("{"+scroll+"next}")
    offer=part("measure","let preserve_ws = matches!", "let mut max_w_cols")
    (work/"float_offer.inc").write_text("{"+offer+"(max_cols,preserve_ws)}")
    src=work/"floats.rs"
    src.write_bytes(Path("oracle/floats.rs").read_bytes())
    run("rustc","--edition=2021","-O","-Coverflow-checks=yes","-L",work,"-lstatic=terminal",src,"-o",work/"floats")
    counts=run(work/"floats")
    out={name:int(n) for name,n in map(str.split,counts.splitlines())}
    assert set(out)=={"scroll","snap","insets","definite","pixels"} and min(out.values())>=1_000_000
    return out
