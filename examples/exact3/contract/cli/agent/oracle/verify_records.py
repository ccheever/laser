"""Exercise reuse against archived tables only, after check.sh has staged the tests."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
from unittest.mock import patch

import mutations as audit


def verify(module, root):
    inputs, _ = audit.stage(module, root/'staged')
    table = root/(module+'.tsv')
    index = table.with_suffix('.json')
    shutil.copyfile(audit.records/table.name, table)
    shutil.copyfile(audit.records/index.name, index)
    prior = json.loads(index.read_text())
    with patch.object(audit,'work',root), patch.object(audit,'records',root), \
         patch.dict(os.environ, CLI_FRESH_MUTATIONS=''):
        saved = audit.recorded(module, inputs)
        assert saved and saved[0] == table
        # Change each live input in isolation, including every transitive
        # import and the binary that enumerated the faults.
        for field in inputs:
            changed = {**inputs, field: inputs[field]+'!'}
            assert audit.recorded(module, changed) is None, field
        for name in ('retained_at','changed_imports','audit_pin','kmutate_sha256',
                     'replay_sha256','command','native_runner_sha256','table_sha256'):
            index.write_text(json.dumps({**prior, name:'changed'}))
            assert audit.recorded(module, inputs) is None, name
        index.write_text(json.dumps(prior))
        for forced in ('1',module):
            os.environ['CLI_FRESH_MUTATIONS'] = forced
            assert audit.recorded(module, inputs) is None
        os.environ['CLI_FRESH_MUTATIONS'] = ''
        with table.open('ab') as stream:
            stream.write(b'!')
        assert audit.recorded(module, inputs) is None
        print(module, 'verified', len(inputs), 'inputs, metadata, forced runs and table corruption')


if __name__ == '__main__':
    for module in sys.argv[1:] or sorted(p.stem for p in audit.repo.glob('*.lsrk')):
        with tempfile.TemporaryDirectory(dir=audit.work) as root:
            verify(module, Path(root))
