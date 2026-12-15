"""Rebuild one changed owner with only the unchanged dependencies it calls."""
import os
from pathlib import Path
import re
import subprocess
import sys

group = Path(__file__).resolve().parents[1]
work = Path(os.environ['TMPDIR']).resolve()


def closure(src):
    dependencies = {
        'vendor/base/text': 'base_find base_scalar base_validate BASE_PAGES BASE_FLAGS base_flags base_whitespace base_control',
        'vendor/base/ascii': 'base_ascii_byte base_ascii_eq',
        'vendor/base/number': 'base_digits',
        'vendor/contract/shared': 'CtUrlSink CtUrlRefusal',
        '../types': 'WebDynamicSanitizeRefusal',
    }
    parts = []
    for path, names in dependencies.items():
        data = (group/(path+'.lsrk')).read_text()
        for name in names.split():
            part = re.search(r'(?m)^(?:pub )?(?:fn|const|record) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',data)[0]
            parts.append(part.replace('pub record ', 'record '))
    parts += [(group/'vendor/contract/url.lsrk').read_text(),src,(group/'oracle/replay.lsrk').read_text()]
    return re.sub(r'(?m)^from .* import .*$', '', '\n'.join(parts))


def check(source, dest):
    path = dest/'mutated.lsrk'
    path.write_text(closure(source))
    wasm = dest/'mutated.wasm'
    subprocess.run([os.environ['LASER'],'build',path,'--release','--lean','--target=wasm32','-o',wasm],check=True)
    subprocess.run(['node',group/'oracle/wasm.mjs',wasm,work/'rows.bin'],check=True,timeout=10)


if __name__ == '__main__':
    check(Path('sanitize.lsrk').read_text(),Path.cwd() if os.environ.get('KMUTATE_ROOT') else work)
