"""One-time export, outside the build. No call to the original blob writer."""
import os,subprocess,sys
from pathlib import Path
w=Path(sys.argv[1]) if len(sys.argv)>1 else Path(os.environ['CARGO_TARGET_DIR'])/'k-intl-pack/ref/js/intl-pack'
src=(w/'src/lib.rs').read_text().replace('use exact_js_intl_catalogue::BlobBuilder;','')
src=src.replace("postcard::to_allocvec(resp.payload.get())","fields(resp.payload.get())")+Path("oracle/fields.rs").read_text()
(w/'examples').mkdir(exist_ok=True)
(w/'examples/provider_fields.rs').write_text(src+Path('oracle/freeze.rs').read_text())
subprocess.run(['cargo','run','--offline','--locked','--release','--example','provider_fields'],check=True,cwd=w)
