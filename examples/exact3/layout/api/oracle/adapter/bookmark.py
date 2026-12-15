"""Rehearse the observe and jobs handoff without editing either checkout."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

API = Path(__file__).resolve().parents[2]


def change(path, old, new):
    text = path.read_text()
    assert text.count(old) == 1, (path, old)
    path.write_text(text.replace(old, new))


def install(tree):
    harness = tree / "observe/oracle"
    marks = harness / "adapter/marks.rs"
    text = marks.read_text().replace("BTreeSet<usize>", "Vec<usize>")
    start = text.index("// Only ColdContext")
    end = text.index("impl Overlays {", start)
    marks.write_text(text[:start] + """impl std::ops::Deref for Overlays {
    type Target=[usize];
    fn deref(&self)->&Self::Target {
        self.cold.get_or_init(|| {
            let mut view=vec![0u64;self.index.len()];
            assert!(k::la_saved_view(&self.index.0,&mut view).unwrap());
            view.into_iter().map(|n|usize::try_from(n).unwrap()).collect()
        })
    }
}
""" + text[end:])
    integrate = harness / "adapter/integrate.py"
    change(integrate, "    src=work/'layout/api/src/incremental'", """    cold=work/'layout/api/src/job/cold.rs'
    signature='Option<&alloc::collections::BTreeSet<usize>>'
    assert cold.read_text().count(signature)==1
    cold.write_text(cold.read_text().replace(signature,'Option<&[usize]>'))
    src=work/'layout/api/src/incremental'""")
    # Keep the original three-arm, fault, instrumentation and producer checks.
    # Link the two new sibling modules into the actual native and Wasm products.
    check = harness / "check.py"
    change(check, "    path=OUT/'observe.lsrk'", """    for name in ['pages.lsrk','bookmarks.lsrk']:
        shutil.copyfile(API/'shared'/name,OUT/name)
    src='from "bookmarks.lsrk" import LaOverlayCursor, la_overlay_begin, la_overlay_next\\n'+src
    src+='\\n'+(API/'oracle/storage/bookmarks.lsrk').read_text().replace('var cursor=', 'var cursor: LaOverlayCursor=')
    path=OUT/'observe.lsrk'""")
    # The previous overlay view binding is now only used by the witness.
    # Keep its original negative test in addition to the new binding.
    change(harness / "bypass.py", "    assert names and names==",
           "    names.add('la_obs_overlay_view')\n    assert names and names==")
    change(harness / "bypass.rs", "    assert!(la_obs_overlay_view", """    let mut keys=[0;8];
    assert_eq!(la_obs_put(&mut keys,u64::MAX,1).unwrap(),1);
    let mut ordered=[0];
    assert!(la_saved_view(&keys,&mut ordered).unwrap());
    assert_eq!(ordered,[u64::MAX]);
    assert!(la_obs_overlay_view""")


def main():
    out = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    out.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        tree = Path(tmp) / "api"
        shutil.copytree(API, tree, ignore=shutil.ignore_patterns("__pycache__"))
        install(tree)
        subprocess.run(["bash", "./check.sh"], cwd=tree / "observe", check=True)


if __name__ == "__main__":
    main()
