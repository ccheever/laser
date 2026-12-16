"""Run kmutate on the changed controller with its real dependencies and fixed vectors."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, 'oracle')
import ios


def fragment(path, name):
    src = Path(path).read_text()
    start = src.index('fn ' + name + '(')
    return src[start:].split('\n\n', 1)[0] + '\n'


def prepare(w):
    root = Path('release')
    oracle = root / 'oracle'
    for path in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(path, w)
    shutil.copy('shared/sign_bundle.lsrk', w)
    prefix = '''from "sign_bundle.lsrk" import XcliSignBundle, xcli_sign_bundle
from "json.lsrk" import base_quote, base_unquote
from "text.lsrk" import base_compare
from "pull.lsrk" import base_pull
from "number.lsrk" import base_digits
'''
    for path, names in [
        ('manual/words', 'xcli_copy'),
        ('parse/line', 'xcli_p_set'),
        ('parse/output', 'xcli_p_b xcli_p_u xcli_p_s xcli_p_close'),
        ('catalog/operations', 'xcli_ct_bool'),
        ('catalog/output', 'xcli_co_find xcli_co_child'),
        ('catalog/version', 'xcli_c_num xcli_c_quoted'),
        ('release/symbols', 'xcli_y_done'),
        ('release/vendor/stamp/stamp', 'ast_step'),
        ('release/sign', 'xcli_sign_choice'),
    ]:
        for name in names.split():
            prefix += fragment(path + '.lsrk', name)
    (w / 'prefix').write_text(prefix)
    (w / 'vectors').write_text(ios.replay(oracle))
    shutil.copy('release/ios.lsrk', w)
    digest = hashlib.sha256(os.environ['K_PIN'].encode())
    for path in sorted(w.iterdir()) + [oracle / name for name in
                                      ('ios.py', 'ios.jsonl', 'ios_vectors.lsrk', 'sweep.py')]:
        digest.update(path.name.encode() + b'\0' + path.read_bytes())
    return digest.hexdigest()


def sweep(refresh=False):
    root = Path('release').resolve()
    result = root / 'ios-mutations.tsv'
    cache = root / 'ios-sweep.json'
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        w = Path(tmp)
        digest = prepare(w)
        if refresh or not cache.exists() or json.loads(cache.read_text())['sha256'] != digest:
            command = ('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                       'cat prefix ios.lsrk vectors > check.lsrk && '
                       '"$LASER" test check.lsrk --pilot-fuel 200000000 --json')
            subprocess.run(['kmutate', 'ios.lsrk', '--root', '.', '--run', command,
                            '--jobs', '1', '--max', '40', '--out', result], cwd=w, check=True)
            cache.write_text(json.dumps(dict(sha256=digest, command=command,
                                             compiler=os.environ['K_PIN']), indent=2) + '\n')
    return json.loads(cache.read_text())


if __name__ == '__main__':
    print(sweep(True))
