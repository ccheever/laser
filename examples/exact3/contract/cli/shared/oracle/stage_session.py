"""Supply the session group's unchanged bodies with their declared siblings."""
from pathlib import Path


def stage_session(cli, work):
    session=cli/'session'
    none,=[s for s in (session/'observe.lsrk').read_text().splitlines()
           if s.startswith('const CLI_SESSION_NONE:')]
    body=(session/'callbacks.lsrk').read_text()
    prefix='from "shared.lsrk" import CliRequest, CliCompletion, CliResult\n'
    end=body.index('pub fn cli_compile_session_compile_path(')
    (work/'session_callbacks.lsrk').write_text(prefix+none+'\n'+body[:end])
    prefix=('from "shared.lsrk" import CliResult\n'
            'from "root.lsrk" import cli_parent, cli_end\n')
    (work/'session_keys.lsrk').write_text(prefix+(session/'cx_keys.lsrk').read_text())
    (work/'root.lsrk').write_bytes((cli/'paths/root.lsrk').read_bytes())
