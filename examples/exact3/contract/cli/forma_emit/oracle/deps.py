from pathlib import Path
import shutil

def stage(work):
    shutil.copyfile('vendor/name.lsrk',work/'name.lsrk')
    lower=Path('vendor/lower')
    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    # Join only the unmodified definitions reachable from whole_var.
    def section(file, begin, end=None):
        body=(lower/(file+'.lsrk')).read_text()
        i=body.index(begin)
        j=body.index(end,i) if end else len(body)
        return body[i:j]
    parts=['from "types.lsrk" import ClRange',
           'from "text.lsrk" import base_scalar, base_whitespace, base_validate',
           section('bytes','const CL_NONE','fn cl_same'),
           section('text','fn cl_params_ident'),
           section('var_tokens','fn cl_params_open','// Flags bit')]
    (work/'lower.lsrk').write_text('\n'.join(parts))

    lower=Path('vendor/forma')
    spelling=[section('css','fn forma_vlower','fn forma_vword'),
              section('grammar','fn forma_equal','fn forma_open'),
              section('names','fn forma_key_size','fn forma_binding'),
              section('public','fn forma_spelled','// Lookup packets')]
    (work/'spelling.lsrk').write_text('\n'.join(spelling))
