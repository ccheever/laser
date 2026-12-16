"""Install the K boundary in a disposable tree and retain original tests."""
from pathlib import Path

here=Path(__file__).resolve().parent
modules=('collect','keys','escape','literals','files','kept','metadata','uses','warnings','schedule','publish_warnings','walk_statements')
bindings=modules


def install(tree,source,digest):
    for name in ('grants.rs','grants/literals.rs'):
        path=Path('contract/cli/src')/name
        old=(source/path).read_text()
        assert old==(tree/path).read_text()
        tests=old[old.index('#[cfg(test)]'):] if '#[cfg(test)]' in old else ''
        code=(here/path.name).read_text()
        (tree/path).write_text('// '+digest+'\n'+code+'\n'+tests)
        assert (tree/path).read_text().endswith(tests)
