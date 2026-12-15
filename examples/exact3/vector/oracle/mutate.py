"""Test the selected replay families in a kmutate working copy."""
import gzip
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from witness import subset, run

crate = "vector"
with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    data = gzip.decompress(Path('oracle/vectors.tsv.gz').read_bytes())
    (work / 'vectors.tsv').write_bytes(data)
    subprocess.run([sys.executable, 'oracle/join.py', crate, '.', directory], check=True)
    source = (work / (crate + '.lsrk')).read_text()
    kinds = sys.argv[1:]
    if "bake" in kinds:
        cut = source.index("@export_abi\nfn test_vector_vectors_0()")
        source = source[:cut] + Path("oracle/storage.lsrk").read_text() + "\n" + source[cut:]
    extra = re.findall(r'^fn (test_vector_private_\w+)\(', source, re.M)
    extra = [name for name in extra if name.split('_')[3] in kinds or name.endswith("_contains")]
    for kind in kinds:
        assert ('\tif not %s_replay_%s(' % (crate, kind)) in source
    status, output = run(work, 'probe', subset(source, kinds, extra))
    print(output)
    if status or not re.search(r'([1-9]\d*)/\1 passed', output):
        sys.exit(1)
