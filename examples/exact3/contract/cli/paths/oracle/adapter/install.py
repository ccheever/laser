"""Install just the claimed bodies. Preserve the original inline tests."""
from pathlib import Path
import runpy

here = Path(__file__).resolve().parent
modules = ('root','workspace_policy','read','walk','exports','package','missing','overlay_lookup','builtins')


def install(tree, source, digest, artifacts):
    dest = tree/'contract/cli/src'
    for name in ('root.rs','workspace_policy.rs','resolve.rs'):
        original = (source/'contract/cli/src'/name).read_text()
        assert (dest/name).read_text()==original
        if name=='resolve.rs':
            tests = original[original.index('#[cfg(test)]'):]
            helper = runpy.run_path(str(here/'assemble.py'))
            code = helper['with_missing'](helper['assemble'](original))
            code = code.replace('exact_filesystem::refuse(', 'crate::workspace_policy::cli_fs::refuse(')
            assert code.endswith(tests)
        else:
            assert '#[cfg(test)]' not in original
            code = (here/name).read_text()
            if name=='workspace_policy.rs':
                code=code.replace('use exact_filesystem::Directory;', '''pub(crate) use cli_k::cli_fs;
use self::cli_fs as exact_filesystem;
use self::cli_fs::Directory;''')
        (dest/name).write_text('// '+digest+'\n'+code)
