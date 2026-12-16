"""Stage the published sibling modules unchanged, including in kmutate copies."""
import shutil
from pathlib import Path

peers='active_policy policy_config context session_state with_context compile_call diagnostics retention cache_tables kept_rows'.split()

def stage(root,work):
    for group,name in [('syntax','document'),('types','checked')]:
        filename=name+'.lsrk'
        owner=root/'../..'/group/'shared'/filename
        shutil.copyfile(owner,work/filename)
    for name in peers:
        shutil.copyfile(root/'../shared'/(name+'.lsrk'),work/(name+'.lsrk'))
    shutil.copyfile(root/'../shared/overlays.lsrk',work/'bulk.lsrk')


def join(root,work):
    modules=(root/'order').read_text().split()
    parts=[]
    for name in modules:
        text=(root/(name+'.lsrk')).read_text()
        if name=='callbacks':
            # with_context imports this group's original continuation.
            # Emit it exactly once in session_callbacks, as the lead does.
            end=text.index('pub fn cli_compile_session_compile_path(')
            none,=[s for s in (root/'observe.lsrk').read_text().splitlines()
                   if s.startswith('const CLI_SESSION_NONE:')]
            prefix='from "shared.lsrk" import CliRequest, CliCompletion, CliResult\n'
            (work/'session_callbacks.lsrk').write_text(prefix+none+'\n'+text[:end])
            text=text[:text.index('pub fn cli_session_resume(')]+text[end:]
        parts.append(text)
    return '\n'.join(parts)


if __name__=='__main__':
    import sys
    root=Path.cwd()
    if len(sys.argv)==2:
        stage(root,Path(sys.argv[1]))
    else:
        (root/'mutant.lsrk').write_text(join(root,root))
