"""Extract the unmodified check bodies and call sites from both test sources.
Only intercept their typed inputs and outputs, in a scratch harness."""
import os,re
from pathlib import Path
work=Path(os.environ["TMPDIR"])/"vector"
s=Path("vector/tests/convergence_boundaries.rs").read_text()
s=s[s.index('use std'):].replace("#[test]","")
for fn in ["gpu_leaf","root_isolation","root_painter_allowlist"]:
    s=s.replace("fn check_"+fn+"(","fn oracle_"+fn+"(")
s=s.replace("let normal_naga:", "crate::game(rc);\n    let normal_naga:")
s=re.sub(r'root.join\(("[^"]+")\)\.(exists|is_file)\(\)',r'crate::file(root,\1,"\2")',s)
(work/"convergence.rs").write_text(s)
s=Path("vector/tests/no_kernel_dep.rs").read_text()
s=s[s.index('use std'):].replace("#[test]","")
s=s.replace("fn check_no_forbidden(","fn oracle_forbidden(")
s=s.replace('let packages = meta','crate::graph(&meta,Some(package),true);\n    let packages = meta')
(work/"kernel.rs").write_text(s)
