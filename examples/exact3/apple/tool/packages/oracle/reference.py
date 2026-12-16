from pathlib import Path
import os

def extract(work):
    n = Path(os.environ['RUST_TREE'])/'apple/tool/src/build/native_views'
    main = n.with_suffix('.rs').read_text()
    calls = (n/'calls.rs').read_text()
    def cut(s, a, b):
        i = s.index(a)
        return s[i:s.index(b, i)]
    code = cut(main,'pub const NATIVE_VIEW_HOOKS','/// Exercise')
    code += 'mod calls {\n'+cut(calls,'pub const WORKER','fn record(')
    code += cut(calls,'pub(super) const HOST','pub(super) fn registry')
    code += calls[calls.index('pub const VIEW_ONLY_ACK'):]+'\n}\n'
    code += Path("oracle/harvest.rs").read_text()
    (work/'reference.rs').write_text(code)
