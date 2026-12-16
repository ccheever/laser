"""Run from the style root, writing results only in storage and scratch."""
import hashlib
import json
import os
import shutil
import sys
from pathlib import Path

here = Path('storage')
sys.path.insert(0, str(Path('oracle').resolve()))
import check as c


def start():
    c.work.mkdir(exist_ok=True, parents=True)
    pin = os.environ['K_PIN']
    c.report['compiler_pin'] = c.run('git', 'rev-parse', '--verify', pin+'^{commit}').strip()
    c.report['rustc'] = c.run('rustc', '--version').strip()
    assert c.report['rustc'].split()[1] == os.environ['RUSTUP_TOOLCHAIN']
    assert c.report['rust_pin']
    c.report['compiler_sha256'] = hashlib.sha256(Path(c.laser).read_bytes()).hexdigest()


def slice_check():
    start()
    stock = c.work/'stock'
    if stock.exists():
        shutil.rmtree(stock)
    c.prepare_generator(c.workspace('stock'))
    ex = stock/'kernel/style/examples'
    ex.mkdir(exist_ok=True)
    shutil.copy('oracle/harvest.rs', ex)
    style = (stock/'kernel/style/src/style.rs').read_text()
    import re
    pixel = re.search(r'(?ms)^pub\(crate\) fn parse_pixel_length.*?^}', style)[0]
    (ex/'pixel.inc').write_text('use exact_num::css_f64 as parse_css_number;\n'+pixel+'\n')
    output = c.cargo('stock', 'run', '-p', 'exact-kernel-style', '--example', 'harvest')
    def records(data):
        return [r for r in data.splitlines() if r.startswith('tactic ')]
    expected = records(Path('oracle/vectors.txt').read_text())
    assert records(output) == expected and expected
    data = b''.join(bytes.fromhex(r.split()[1]) for r in expected)
    payload = ''.join('\\x%02x'%x for x in data)
    case = f'const KS_TACTIC: Slice[u8]=b"{payload}"\n'+Path('oracle/tactic.lsrk').read_text()
    body = c.source([c.base_text, 'types', 'words', 'position_try'])
    c.stage = c.report['rung1']
    src = c.work/'tactic.lsrk'
    src.write_text(body)
    c.verify(src,'native64')
    c.stage = c.report['rung2']
    src.write_text(body+case)
    result = json.loads(c.run(c.laser,'test',src,'--json'))
    assert result['ok'] and result['arms']==c.arms and result['passed']==1
    assert [r['status'] for r in result['entries']]==['complete']
    src.write_text(body.replace('top^2','top^1')+case)
    rejected = json.loads(c.run(c.laser,'test',src,'--json',rejected=True))
    assert rejected['failed']==1 and rejected['arms']==c.arms
    c.stage.update(vectors=len(expected), passed=result['passed'], arms=c.arms, refused=['opposites'])


if __name__ == '__main__':
    try:
        slice_check()
    except Exception as error:
        c.report['failures'].append(str(error))
        raise
    finally:
        (here/'evidence.json').write_text(json.dumps(c.report,indent=2)+'\n')
