"""One-time export, outside the build. No call to the original blob writer."""
import os,subprocess
from pathlib import Path
w=Path(os.environ['CARGO_TARGET_DIR'])/'k-intl-pack/ref/js/intl-pack'
src=(w/'src/lib.rs').read_text().replace('use exact_js_intl_catalogue::BlobBuilder;','')
(w/'examples').mkdir(exist_ok=True)
(w/'examples/freeze.rs').write_text(src+Path('oracle/freeze.rs').read_text())
subprocess.run(['cargo','run','--offline','--locked','--release','--example','freeze'],check=True,cwd=w)
