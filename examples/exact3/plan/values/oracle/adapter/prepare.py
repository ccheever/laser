"""Build a private workspace with the pinned manifests, lockfile and tests."""
from pathlib import Path
import shutil

def prepare(rust, dest):
    dest.mkdir(exist_ok=True)
    for f in rust.iterdir():
        if f.name not in ['plan','.git','target'] and not (dest/f.name).is_symlink():
            (dest/f.name).symlink_to(f)
    shutil.copytree(rust/'plan',dest/'plan',dirs_exist_ok=True)
    page=dest/'plan/src/page.rs'
    page.write_text(page.read_text().split('impl Default for Page')[0]+Path(__file__).with_name('page.rs').read_text())
    (dest/'plan/tests/values_bridge.rs').write_text("""
use exact_plan::{page::Page, Value};
#[test]
fn page_bridge() {
    for w in 0..65536 {
        let bits = w | (w << 16);
        let p = Page::from_bits(bits);
        assert_eq!(p.bits(), if w & 16384 == 0 { bits & !32768 } else { bits });
        assert_eq!(p.field("onLine"),Some(Value::Bool(w&2==0)));
        assert_eq!(p.field("restores"),Some(Value::Number(w as f64)));
        assert_eq!(p.field("name"),None);
        assert_eq!(p.in_background(), p.background.unwrap_or(p.hidden));
    }
}
""")
