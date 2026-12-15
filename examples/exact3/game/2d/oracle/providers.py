"""Select whole definitions from immutable provider snapshots for the joined driver."""
import re

def dependencies(root):
    def functions(name,*wanted):
        text=(root/'vendor/game'/(name+'.lsrk')).read_text()
        bodies=[]
        for fn in wanted:
            m=re.search(r'^(?:pub )?fn '+fn+r'\(.*(?:\n\t.*)+',text,re.M)
            assert m,fn
            bodies.append(m[0]+'\n')
        return '\n'.join(bodies)
    return '\n'.join([
        functions('math/vector','gm_finite'),
        functions('math/shader_fns','gm_u32'),
        functions('fx/definition','fx_mul','fx_mix'),
        functions('fx/history','fx_time','fx_plus'),
        functions('fx/effect','fx_negative'),
        functions('fx/look','fx_density','fx_seed','fx_look','fx_deadline')
    ])+'\n'
