"""Import the transitive pose math bodies unchanged from the pinned provider."""
from pathlib import Path
import re


def pose_math():
    root=Path(__file__).resolve().parents[1]/'vendor/game/math'
    bodies={}
    constants=[]
    for name in ('shader_fns','shaders/definitions','scalar','mix','vector'):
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
    for entry in ('gm_admitted','gm_pose_lerp'):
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
