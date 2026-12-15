"""Import the transitive pose math bodies unchanged from the pinned provider."""
from pathlib import Path
import re


def pose_math(spatial=False,records=False):
    root=Path(__file__).resolve().parents[1]/'vendor/game/math'
    bodies={}
    constants=[]
    for name in ('shader_fns','shaders/definitions','scalar','mix','vector','turn'):
        source=(root/(name+'.lsrk')).read_text()
        constants.extend(re.findall(r'^const GM_.*$',source,re.M))
        for match in re.finditer(r'^(?:pub )?fn (gm_\w+)\([^\n]*\n(?:\t[^\n]*\n)+',source,re.M):
            key=match[1]
            assert key not in bodies, key
            bodies[key]=match[0]
    required=set()
    def visit(fn):
        if fn in required: return
        required.add(fn)
        for call in re.findall(r'\b(gm_\w+)\(',bodies[fn]):
            visit(call)
    if records: visit('gm_round')
    if spatial:
        for fn in ('gm_min','gm_max','gm_abs','gm_v3_sub','gm_v3_length'):
            visit(fn)
    for entry in ('gm_admitted','gm_pose_lerp','gm_floor','gm_tan','gm_q_rotate','gm_v3_dot','gm_lerp'):
        visit(entry)
    declarations=(root/'types.lsrk').read_text()
    return '\n'.join([declarations,*constants,*(v for k,v in bodies.items() if k in required)])+'\n'


if __name__=='__main__':
    print(pose_math())


def index_data():
    """AVL operations through gd_op, including the provider's free links."""
    root=Path(__file__).resolve().parents[1]/'vendor/game/data'
    none=re.search(r'^const GD_NONE:.*$',(root/'text.lsrk').read_text(),re.M)[0]
    types=(root/'types.lsrk').read_text()
    index=(root/'index.lsrk').read_text().split('@export_abi\npub fn gd_walk')[0]
    return none+'\n'+types+'\n'+index+'\n'


def receipts(standalone=False):
    """Borrow only the UTF-8 and wire operations called by the renderer."""
    vendor=Path(__file__).resolve().parents[1]/'vendor'
    data=vendor/'game/data'
    text=(data/'text.lsrk').read_text()
    none=re.search(r'^const GD_NONE:.*$',text,re.M)[0]
    source='\n'.join([(vendor/'base/text.lsrk').read_text(),text,(data/'codec.lsrk').read_text(),(data/'refusal.lsrk').read_text()])
    return ('\n'+none+'\n' if standalone else '\n')+functions(source,[
        'base_scalar','base_validate','gd_utf8','gd_copy','gd_width','gd_canonical32',
        'gd_canonical64','gd_put','gd_limit','gd_len','gd_refusal','gd_argument'])


def functions(source,names):
    pieces={m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n)+',source,re.M)}
    return '\n'.join(pieces[n] for n in names)+'\n'


def key_data():
    vendor=Path(__file__).resolve().parents[1]/'vendor'
    digest=(vendor/'game/data/digest.lsrk').read_text()
    text=(vendor/'base/text.lsrk').read_text()
    sha=(vendor/'gpu/manifest/hash.lsrk').read_text().split('@export_abi')[0]
    return sha+functions(digest,['gd_fnv','gd_fnv1a'])+functions(text,['base_compare'])


def gpu_rows():
    vendor=Path(__file__).resolve().parents[1]/'vendor/gpu/device'
    return functions((vendor/'types.lsrk').read_text(),['gd_block','gd_compressed','gd_pixel','gd_bytes','gd_rows','gd_row'])+functions((vendor/'commands.lsrk').read_text(),['gd_sampler'])
