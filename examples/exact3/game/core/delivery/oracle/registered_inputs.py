"""Identify the provider graph and the exact two generated siblings."""
import hashlib
from pathlib import Path
import tempfile
from registered import delivery, modules, generators, stage


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(folder=None):
    core = delivery.parent
    files = ['shared/' + f for f in modules]
    files += ['oracle/base/' + f for f in generators]
    files += ['delivery/' + f + '.lsrk' for f in ('registered', 'payload')]
    files += ['delivery/oracle/' + f for f in (
        'registered.py', 'registered_cases.lsrk', 'payload_cases.lsrk',
        'fault.sh', 'fault.mjs', 'sweep.sh')]
    # Hash the generator inputs too. The generated wire and mail siblings
    # select only parts of these source files.
    files += ['base/join', 'types.lsrk', 'delivery/counts.lsrk', 'delivery/values.lsrk',
              'delivery/reader.lsrk', 'delivery/vendor/game/data/codec.lsrk',
              'history/vendor/game/data/wire.lsrk']
    files += [f for f in (core/'base/join').read_text().splitlines()
              if f.startswith('vendor/game/data/current/')]
    result = {f: digest(core/f) for f in files}
    with tempfile.TemporaryDirectory() as tmp:
        stage(Path(tmp))
        for f in ('data_codec.lsrk', 'mail_ops.lsrk'):
            result['generated/' + f] = digest(Path(tmp)/f)
            if folder is not None:
                assert result['generated/' + f] == digest(folder/f)
    return result
