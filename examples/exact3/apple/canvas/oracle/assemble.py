from pathlib import Path
import os, re, shutil, sys
sys.path.insert(0,str(Path('../oracle').resolve()))
from join import take

here=Path.cwd()
work=Path(os.environ['TMPDIR'])
def stage():
    for p in Path('vendor').rglob('*.lsrk'):
        assert p.read_bytes()==(Path('../..')/p.relative_to('vendor')).read_bytes(),p
    shutil.copy('../types.lsrk',work)
    return '\n'.join([
        (here/'src/commands.lsrk').read_text(),
        Path('vendor/canvas/codes.lsrk').read_text(),
        take('canvas/list','canvas_SEAL_BYTES canvas_MAGIC canvas_VERSION canvas_arity canvas_bits canvas_at canvas_finite canvas_id canvas_enum canvas_known canvas_operands canvas_walk'),
        take('canvas/lib','canvas_word'),take('canvas/seam','canvas_copy'),
        take('num/writer','num_bytes'),take('num/text','num_ascii num_unsigned'),
        Path('replay.lsrk').read_text()])
if __name__=='__main__':
    (work/'unit.lsrk').write_text(stage())
