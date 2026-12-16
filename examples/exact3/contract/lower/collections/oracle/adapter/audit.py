"""Re-run the four Cargo test executables one case per trace file."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def audit(work):
    text = (work / 'contract-lower.log').read_text()
    binaries = dict(re.findall(r'Running tests/(\w+)\.rs \((.+)\)', text))
    cases = sorted({json.loads(line)[0] for line in (work / 'inputs').read_text().splitlines()})
    result = ['file\ttest\tobserved']
    folder = work / 'reach'
    folder.mkdir(exist_ok=True)
    for case in cases:
        name, test = case.split('::', 1)
        trace = folder / case
        trace.unlink(missing_ok=True)
        abi = folder / (case+'.abi')
        abi.unlink(missing_ok=True)
        cmd = [binaries[name], '--exact', test, '--test-threads=1']
        output = subprocess.run(cmd, check=True, text=True, stdout=subprocess.PIPE,
            cwd=work/'exact3/contract/lower', env=dict(os.environ, CL_COLLECTION_TRACE=str(trace), CL_ABI_TRACE=str(abi)))
        if '1 passed; 0 failed' not in output.stdout:
            raise RuntimeError(output.stdout)
        observed = sorted(set(trace.read_text().splitlines())) if trace.exists() else []
        if abi.exists():
            services = {line.split('\t')[2] for line in abi.read_text().splitlines()}
            observed.extend(sorted(s for s in services if s.startswith(('ct_', 'cs_'))))
        result.append(f"{name}\t{test}\t{' '.join(observed) or '-'}")
    return '\n'.join(result) + '\n'


if __name__ == '__main__':
    sys.stdout.write(audit(Path(sys.argv[1]).resolve()))
