"""Harvest pure subexpressions of framework inspection before host effects."""
from pathlib import Path
import os

def extract_images(work):
    rust=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/native_views/frameworks.rs').read_text()
    txt=Path("oracle/images.rs").read_text()
    def region(begin,end):
        start=rust.index(begin)
        return rust[start:rust.index(end,start)]
    for tag,code in [
        ("TARGET_BODY",region('let (arch, os)','let name = path')),
        ("RPATH_BODY",region('let (base, rpath)','let root = base.join')),
        ("RPATH_ARGS",region('args.extend(strings(&["-Xlinker"','\n    }')),
        ("ID_BODY",region('let id = match','if tool(&["otool"')),
        ("DEPS_BODY",region('let dependencies = tool','let plist = path').split('?',1)[1]),
        ("REQUIRE_BODY",region('for required in &framework.dependencies','framework.stage(&root)')),
    ]:
        txt=txt.replace(tag,code)
    (work/'images.rs').write_text(txt)
