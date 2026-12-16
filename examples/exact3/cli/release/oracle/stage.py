"""Assemble the release dependencies in the lead's order."""
import join


def stage(work, admission=False):
    # The macOS mutation driver selects only the packaging functions.
    # Admission owns the platform's presentation-failure path separately.
    groups = ('manual', 'parse', 'release', 'catalog', 'fix')
    if admission:
        groups += ('admission',)
    join.stitch(work, [r for r in join.groups() if r['group'] in groups])
    return (work / 'joined.lsrk').read_text()
