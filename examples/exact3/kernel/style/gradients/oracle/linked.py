"""Use the parent's production join and its exact module selector."""
import csv, os, runpy, sys
from pathlib import Path
from focus import focus
import groups

modules='gradient_ramp grammar_ops wide_values paint role_sheet'.split()

def link(tests, api_path=None):
    # The writer manifests determine the sources. The parent ledger also
    # checks ownership for every other group, independently of this build.
    argv=sys.argv
    try:
        sys.argv=[argv[0],'build']
        import check
    finally:
        sys.argv=argv
    with open('GROUPS.tsv') as stream:
        paths=[str(p.with_suffix('')) for row in csv.DictReader(stream,delimiter='\t')
               for p in groups.group_paths(Path(row['group']))]
    body=check.production(paths)
    groups.declared(body)
    if api_path:
        runpy.run_path('shared/oracle/color_api.py')['verify']()
        api=runpy.run_path('shared/vendor.py')['module'](body,modules)
        api_path.write_text(api)
    main=check.source([p for p in paths if p.startswith('gradients/')])
    assert body.count(main)==1
    selected=focus(body,main,tests)
    groups.declared(selected)
    return selected
