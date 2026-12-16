from pathlib import Path
import os, re, shutil, sys
sys.path.append(str(Path('../oracle').resolve()))
from join import take

here=Path.cwd()
work=Path(os.environ['TMPDIR'])
def stage():
    latest=max(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))
    for p in Path('vendor').rglob('*.lsrk'):
        source=Path('../..')/p.relative_to('vendor')
        if p.is_relative_to('vendor/base/snapshot'):source=latest/p.name
        assert p.read_bytes()==source.read_bytes(),(p,source)
    print('Verified vendored files including base snapshot',latest.name,flush=True)
    shutil.copy('../types.lsrk',work)
    for name in ("hooks","labels","frames","wakes","sessions","revisions"):shutil.copy("../shared/"+name+".lsrk",work)
    return '\n'.join([
        Path('src/session.lsrk').read_text().split('// The host')[0],
        Path('src/min_content.lsrk').read_text().split('// Width')[0],
        (here/'src/commands.lsrk').read_text(),
        Path('vendor/canvas/codes.lsrk').read_text(),
        take('canvas/list','canvas_SEAL_BYTES canvas_MAGIC canvas_VERSION canvas_arity canvas_bits canvas_at canvas_finite canvas_id canvas_enum canvas_known canvas_operands canvas_walk'),
        take('canvas/lib','canvas_word'),take('canvas/seam','canvas_copy'),
        take('num/writer','num_bytes'),take('num/text','num_ascii num_unsigned'),
        Path('replay.lsrk').read_text(),unicode(),Path('src/roster.lsrk').read_text(),Path('src/publication.lsrk').read_text(),'// The host'+Path('src/session.lsrk').read_text().split('// The host',1)[1],Path('src/min_content.lsrk').read_text().split('// Width')[1]])

def unicode():
    files=['vendor/text/tables/'+n+'.lsrk' for n in ('gen_lb','gen_grapheme','trie','lb','grapheme')]
    files+=['vendor/text/engine/core/'+n+'.lsrk' for n in ('work','grapheme','linebreak')]
    src='\n'.join([take('base/snapshot/007/text','base_scalar base_validate base_emit base_encode_scalar'),
        take('base/snapshot/007/radix','base_nibble base_hex4 base_hex4_strict'),take('base/snapshot/007/json','base_unit'),
        take('text/engine/shared','TeWork TeGraphemeState TeGraphemeCursor TeToken TeBreakState'),
        *(Path(f).read_text() for f in files)])
    return re.sub('^from .*|^@export_abi\n|^pub (?=fn )','',src,flags=re.M)
