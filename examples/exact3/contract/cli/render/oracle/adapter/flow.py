"""Detect both a skipped K call and a discarded K result at each adapter entry."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

here = Path(__file__).resolve().parent
cli = here.parents[2]
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'contract-check'
rust = Path(os.environ['RUST_TREE']).resolve()
os.environ['TMPDIR'] = str(work)
answers = {
    'excerpt': 'contract::excerpt(error)',
    'excerpt_with': 'crate::original::excerpt_with(error, crate::overlay)',
    'quoted': 'crate::original::quoted(s, line, col, end)',
    'cap_diagnostics': 'contract::cap_diagnostics(all.clone())',
    'unified': 'crate::diff::unified(path, before, after)',
}


def build(sources, entry=None):
    for module, source in sources.items():
        if entry and 'fn '+entry+'(' in source:
            start = source.index('{', source.index('fn '+entry+'('))
            end = source.index('\n}', start)+2
            # Evaluate the original answer before the adapter consumes the arguments.
            closure = source[source.rindex('->',0,start):end]
            body = ('{\n    let answer = '+answers[entry]+';\n'
                    '    if !crate::skip() { let _ = (|| '+closure+')(); }\n'
                    '    answer\n}')
            source = source[:start]+body+source[end:]
        (work/('probe_'+module+'.rs')).write_text(source)
    subprocess.run(['rustc','@'+str(work/'flow.args')],cwd=rust,check=True)


def probe(entry, mode, code, stdout):
    result = subprocess.run([work/'flow',entry,mode],cwd=work,text=True,stdout=subprocess.PIPE)
    if (result.returncode,result.stdout.strip()) != (code,stdout):
        raise RuntimeError((entry,mode,result.returncode,result.stdout))
    return result.returncode


def check_path(paged):
    sources = {}
    entries = []
    for module in ('diff','excerpt'):
        source = (here/(module+'.rs')).read_text()
        # Expose the private test helper as in the lead's sweep. Ignore packing helpers.
        source = source.replace('#[cfg(test)]\nfn ', 'pub fn ')
        if paged:
            source = source.replace('const FORCE_PAGES: bool = false;', 'const FORCE_PAGES: bool = true;')
        sources[module] = source
        entries += re.findall(r'^pub(?:\([^)]*\))?\s+fn\s+(\w+)\(',source,re.M)
    assert sorted(entries)==sorted(answers), entries
    shutil.copyfile(here/'flow.rs',work/'flow.rs')
    args = (work/'sweep.args').read_text().splitlines()
    args[args.index(str(work/'sweep.rs'))] = str(work/'flow.rs')
    args[args.index('-o')+1] = str(work/'flow')
    (work/'flow.args').write_text('\n'.join([*args,'-A','dead_code'])+'\n')
    build(sources)
    for entry in entries:
        probe(entry,'control',0,'')
    refused = {}
    for entry in entries:
        build(sources,entry)
        refused[entry] = dict(skip_exit=probe(entry,'skip',7,f'unmarked {entry} 0'),
                              discard_exit=probe(entry,'discard',7,f'unmarked {entry} 1'))
        print('refused skip and discarded reply',entry)
    return dict(entries=refused,entry_count=len(entries),skips_refused=len(refused),
                discarded_results_refused=len(refused))


if __name__=='__main__':
    report = cli/'render/evidence.json'
    data = json.loads(report.read_text())
    try:
        data['adapter_controls'] = check_path(False)
        data['paged_adapter_controls'] = check_path(True)
    except Exception:
        data['failed_steps'].append('adapter_controls')
        raise
    finally:
        report.write_text(json.dumps(data,indent=2)+'\n')
