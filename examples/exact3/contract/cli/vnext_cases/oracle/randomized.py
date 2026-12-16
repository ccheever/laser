"""Compare generated calls with the pinned Rust implementations."""
import json
import shutil
from pathlib import Path


def between(text, start, end):
    i = text.index(start)
    return text[i:text.index(end,i)]


def compare(work, cli, run, args):
    main = (cli/'tests/vnext/main.rs').read_text()
    # Supply borrowed properties to the original helper bodies. The full
    # kernel is used separately for every recording from the actual suite.
    helpers = between(main,'pub(crate) struct EmptySource;', 'pub(crate) fn boot<')
    helpers += between(main,'pub(crate) fn view_id<', '/// Property')
    (work/'fixture_reference.rs').write_text(helpers)
    edits = (cli/'src/edits.rs').read_text()
    fn = between(edits,'pub(crate) fn apply_replacements(', '\n}')
    (work/'edits_reference.rs').write_text(fn+'\n}\n')
    shutil.copy('oracle/adapter/scan.rs', work/'adapter.rs')
    results = {}
    for name,lib in [('generate','scanner'),('property_inputs','fixture'),
                     ('edit_inputs','edits'),('tree_inputs','trees')]:
        shutil.copy('oracle/'+name+'.rs',work)
        run('rustc','--edition=2024','-O',name+'.rs',*args,'-L','native=.',
            '-lstatic='+lib,'-o',name)
        counts = json.loads(run('./'+name))
        print(name,counts)
        results.update(counts)
    for key in ['inputs','paged_inputs','view_id','text_of','query','apply','cst_query']:
        assert results[key]>=1_000_000, (key,results)
    return results
