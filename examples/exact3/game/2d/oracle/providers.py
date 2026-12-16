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
    types=(root/'vendor/game/math/types.lsrk').read_text()
    return '\n'.join([
        types[types.index('record GMTurn:'):types.index('record GMV2:')],
        (root/'vendor/game/math/turn.lsrk').read_text().replace('@export_abi\n',''),
        functions('math/scalar','gm_signed','gm_nan','gm_atan','gm_atan2'),
        functions('math/vector','gm_finite'),
        functions('math/shader_fns','gm_u32'),
        functions('math/shaders/expand','gm_matches'),
        functions('data/text','gd_utf8'),
        (root/'vendor/game/data/types.lsrk').read_text().split('\n\n',1)[0],
        functions('data/digest','gd_keyed','gd_sip_round','gd_rounds32','gd_permute',
                  'gd_single','gd_compress','gd_pending','gd_word','gd_hash_raw','gd_finish',
                  'gd_fnv','gd_hasher','gd_hash_bytes','gd_fnv1a'),
        functions('asset/lib','ga_put','ga_wide','ga_copy','ga_hash'),
        functions('asset/record','ga_palette','ga_put_rect','ga_body','ga_write_rects','ga_write_picture'),
        functions('asset/catalogue','ga_write_catalogue'),
        functions('fx/minify','fx_space','fx_word','fx_pair','fx_name','fx_compact'),
        functions('fx/definition','fx_mul','fx_mix'),
        functions('fx/history','fx_time','fx_plus'),
        functions('fx/effect','fx_negative'),
        functions('fx/look','fx_density','fx_seed','fx_look','fx_deadline')
    ])+'\n'
