"""Test the selected replay families in a kmutate working copy."""
import gzip
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from witness import subset, run

crate = "canvas"
with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    data = gzip.decompress(Path('oracle/vectors.tsv.gz').read_bytes())
    (work / 'vectors.tsv').write_bytes(data)
    subprocess.run([sys.executable, 'oracle/join.py', crate, '.', directory], check=True)
    source = (work / (crate + '.lsrk')).read_text()
    cut = source.index("@export_abi\nfn test_canvas_vectors_0()")
    source = source[:cut] + Path("oracle/private.lsrk").read_text() + "\n" + source[cut:]
    kinds = sys.argv[1:]
    extra = re.findall(r'^fn (test_canvas_private_\w+)\(', source, re.M)
    extra = [name for name in extra if name.split('_')[3] in kinds]
    for kind in kinds:
        assert ('\tif not %s_replay_%s(' % (crate, kind)) in source
    status, output = run(work, 'probe', subset(source, kinds, extra))
    print(output)
    if status or not re.search(r'([1-9]\d*)/\1 passed', output):
        sys.exit(1)
