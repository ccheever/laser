"""One unmodified replay per seeded mutation. No Cargo or reference regeneration."""
from check import root,work,source,replay,laser
from pathlib import Path
import subprocess,tempfile,resource,sys,re
# A comparison fault can remove the only exit of a native loop.
resource.setrlimit(resource.RLIMIT_CPU,(15,16))
with tempfile.TemporaryDirectory(dir=work) as d:
    p=Path(d)/'mutated.lsrk'
    tests=replay()
    if sys.argv[1:]==['scan']:
        # Only the filesystem-free selector can be called from this cursor.
        # Compile that complete dependency, its harvested observations and
        # every scan trace without the unrelated schema and digest modules.
        selection=(root/'surface.lsrk').read_text().split('// Project a canonical')[0]
        cursor=(root/'scan.lsrk').read_text()
        protocol=(root/'oracle/protocol.lsrk').read_text()
        traces=protocol[protocol.index('// The stream includes'):protocol.index('pub fn test_cli_publish_dynamic_needles')]
        cases=re.findall(r'(?m)^pub fn test_cli_publish_(?:mtime|default)_\d+.*\n\t.*(?:\n\t.*)*',tests)
        assert cases and 'cli_surface_scan(' in traces
        p.write_text('\n'.join([selection,cursor,traces,*cases]))
    else:
        p.write_text(source(root)+'\n'+tests)
    raise SystemExit(subprocess.call([laser,'test',p]))
