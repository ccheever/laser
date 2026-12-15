"""Install just the claimed bodies. Preserve the original inline tests."""
from pathlib import Path

here = Path(__file__).resolve().parent
modules = ('root','workspace_policy','read','walk','exports')


def install(tree, source, digest):
    dest = tree/'contract/cli/src'
    for name in ('root.rs','workspace_policy.rs','resolve.rs'):
        original = (source/'contract/cli/src'/name).read_text()
        assert (dest/name).read_text()==original
        if name=='resolve.rs':
            tests = original[original.index('#[cfg(test)]'):]
            code = original[:original.index('pub(crate) fn lexical(')]
            code += (here/'lexical.rs').read_text()
            code += original[original.index('\n/// A `.contract` file'):original.index('pub(crate) fn package_entry(')]
            code += (here/name).read_text()+'\n'+tests
            assert code.endswith(tests)
        else:
            assert '#[cfg(test)]' not in original
            code = (here/name).read_text()
        (dest/name).write_text('// '+digest+'\n'+code)
