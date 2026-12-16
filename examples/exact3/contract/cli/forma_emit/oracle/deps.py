from pathlib import Path
import errno,os,runpy,shutil

def stage(work):
    peer=Path(os.environ.get('FE_SHARED','..')).resolve()
    for module in ['shared.lsrk','shared/app_params.lsrk',
                   'shared/context.lsrk','shared/session_state.lsrk',
                   'shared/compile_call.lsrk','shared/diagnostics.lsrk','shared/with_context.lsrk',
                   'shared/css_admission.lsrk','shared/import_sources.lsrk']:
        dest=work/Path(module).name
        dest.unlink(missing_ok=True)
        try:
            os.link(peer/module,dest)
        except OSError as error:
            if error.errno!=errno.EXDEV: raise
            shutil.copyfile(peer/module,dest)
    # Resolve selection against this checkout, including a mutated copy.
    stage_sources=runpy.run_path(str(peer/'shared/oracle/stage_sources.py'))['stage_sources']
    if Path.cwd().name=='forma_emit':
        stage_sources(Path.cwd().parent,work)
    else:
        local=work/'stage'/'forma_emit'
        local.mkdir(parents=True,exist_ok=True)
        for name in ('css.lsrk','sources.lsrk'): shutil.copyfile(name,local/name)
        stage_sources(local.parent,work)
    stage_session=runpy.run_path(str(peer/'shared/oracle/stage_session.py'))['stage_session']
    stage_session(peer,work)
    # The lead stages request and resume. Also expose the owner's op 34
    # constructor. Design overlays are separate from Contract file overrides.
    callbacks=(peer/'session/callbacks.lsrk').read_text()
    start=callbacks.index('pub fn cli_compile_session_check_path_source(')
    with (work/'session_callbacks.lsrk').open('a') as out:
        out.write(callbacks[start:callbacks.index('// Caller drops staged',start)])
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
    shutil.copyfile('cascade_rows.lsrk',work/'cascade_rows.lsrk')

    exchange=['from "text.lsrk" import base_validate, base_whitespace, base_scalar',
        section('lex','fn forma_white','// 0 stops'),
        section('grammar','const FORMA_SHORT','fn forma_equal'),
        section('css','const FORMA_VALUE_BYTES','fn forma_vdigit'),
        section('css','fn forma_vdepth','fn forma_vclose'),
        section('comments','// Replace a comment'),
        section('blocks','// Diagnostic lists')]
    (work/'exchange.lsrk').write_text('\n'.join(exchange))
