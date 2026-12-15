from pathlib import Path
import os

here=Path(__file__).parent
style=Path("workspace/engine/core/src/style_ir")
for name,start in [("range.rs","pub fn font_size("),("face.rs","impl TextFace {")]:
    p=style/name
    source=p.read_text()
    assert source.count(start)==1
    p.write_text(source[:source.index(start)]+(here/name).read_text())
