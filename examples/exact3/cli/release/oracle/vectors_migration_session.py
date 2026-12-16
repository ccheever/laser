from pathlib import Path
import shutil
from sweep import fragment


def prefix(work, common):
    vendor = Path('admission/vendor/session')
    shutil.copyfile(vendor/'shared.lsrk', work/'contract_cli.lsrk')
    sentinel = next(s for s in (vendor/'observe.lsrk').read_text().splitlines()
                    if s.startswith('const CLI_SESSION_NONE:'))
    return sentinel+'\n'+fragment(vendor/'session.lsrk','cli_compile_session_new')


def replay(oracle):
    return (oracle/'migration_session_edges.lsrk').read_text()
