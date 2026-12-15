from pathlib import Path
import re, sys
# Keep the snapshot unchanged. Only the checked decoder and UTF-8 encoder
# are needed here, neither the large case tables nor the vendor tests.
s=Path('vendor/base/text.lsrk').read_text()
with Path(sys.argv[1]).open('w') as f:
    for name in ['base_scalar','base_emit']:
        f.write(re.search(r'(?m)^(?:pub )?fn '+name+r'\(.*?\n\n',s,re.S)[0])
    for name in ['types','flow','law','printable','diagnostic','paragraph']:
        f.write(Path(name+'.lsrk').read_text()+'\n')
