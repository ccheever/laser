"""Require execution of every named unit and integration case in scope."""
from pathlib import Path
import os,re

def verify(src,log):
    counts={}
    for file in ('src/host.rs','src/window_change_tests.rs','src/window_tests.rs','tests/surface.rs'):
        text=(src/file).read_text()
        names=re.findall(r'#\[test\](?:\s*#\[[^\n]*\])*\s+fn (\w+)\(',text)
        assert len(names)==text.count('#[test]') and names,file
        missing=[n for n in names if n+' ... ok' not in log]
        assert not missing,(file,missing)
        counts[file]=len(names)
    return counts

if __name__=="__main__":
    work=Path(os.environ["TMPDIR"])/"integration"
    stock=Path(os.environ["RUST_TREE"])/"gpu/metal"
    print(verify(stock,(work/"metal.log").read_text()+(work/"conversion.log").read_text()))
