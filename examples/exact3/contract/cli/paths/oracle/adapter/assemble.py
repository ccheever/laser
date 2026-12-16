"""Keep Rust layouts, constants, signatures that only forward, and tests."""
from pathlib import Path

here = Path(__file__).resolve().parent


def assemble(source):
    def between(start, end):
        return source[source.index(start):source.index(end, source.index(start))]

    return ''.join([
        source[:source.index('/// The modules every app')],
        between('/// Where a loaded source', 'impl Origin {'),
        between('pub(crate) struct Resolved {','impl Resolved {'),
        between('pub(crate) fn read_under(', 'pub(crate) fn resolve_reading_in('),
        between('pub(crate) fn resolve_view(', 'pub(crate) fn resolve_view_in('),
        between('pub(crate) struct PackageDesign {','pub(crate) fn package_design('),
        (here/'lexical.rs').read_text(),
        (here/'resolve.rs').read_text(),
        (here/'resolution.rs').read_text(),
        source[source.index('#[cfg(test)]'):],
    ])


def with_missing(body):
    """Use the local K dependency for real requests only."""
    hook = 'crate::cx::missing_file_key('
    assert body.count(hook)==1
    assert body.count('exact_module_schema::local::')==2
    body = body.replace('exact_module_schema::local::','cli_local_schema::local::')
    marker = body.index('#[cfg(test)]')
    return (body[:marker].replace(hook,'missing_file_key(')
            + (here/'missing.rs').read_text() + body[marker:])
