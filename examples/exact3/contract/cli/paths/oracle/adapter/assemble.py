"""Keep Rust layouts, constants, signatures that only forward, and tests."""
from pathlib import Path

here = Path(__file__).resolve().parent


def assemble(source):
    def between(start, end):
        return source[source.index(start):source.index(end, source.index(start))]

    return ''.join([
        source[:source.index('impl Origin {')],
        between('pub(crate) struct Resolved {','impl Resolved {'),
        between('pub(crate) fn read_under(', 'pub(crate) fn resolve_reading_in('),
        between('pub(crate) fn resolve_view(', 'pub(crate) fn resolve_view_in('),
        between('pub(crate) struct PackageDesign {','pub(crate) fn package_design('),
        (here/'lexical.rs').read_text(),
        (here/'resolve.rs').read_text(),
        (here/'resolution.rs').read_text(),
        source[source.index('#[cfg(test)]'):],
    ])
