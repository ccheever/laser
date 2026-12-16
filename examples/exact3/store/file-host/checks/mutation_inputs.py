"""Recreate each fixed-vector replay and require a valid mutation result."""
import csv
import json
import os
from pathlib import Path
import sys
import tempfile

sys.path.insert(0,'oracle')


def unexpected(*args):
    raise AssertionError("mutation input or result changed in "+str(current))


def batch(folder,program,prefix):
    rows=(folder/'vectors.txt').read_text().splitlines()
    return folder/'mutations.tsv',program(rows),prefix


if __name__=='__main__':
    # No Rust build or reference is needed to regenerate the replay code.
    with tempfile.TemporaryDirectory() as out:
        os.environ['CARGO_TARGET_DIR']=out
        os.environ.setdefault('RUST_TREE',out)
        os.environ.pop('FH_FORCE_MUTATIONS',None)
        sys.argv[1:]=['build']
        import run
        import mutations
        import group
        sys.argv.append('mutant')
        total=0
        with open('GROUPS.tsv') as file:
            for row in csv.DictReader(file,delimiter='\t'):
                current=Path(row['group'])
                if current.name=='core':
                    raw=run.sources()
                    batches=[batch(path,run.tests,'') for path in (Path('oracle'),current/'oracle')]
                else:
                    group.group=current
                    group.oracle=current/'oracle'
                    group.deps.clear()
                    raw=group.setup()
                    batches=[batch(group.oracle,group.check_code,'reject_')]
                run.evidence['rung2']={}
                mutations.sweep(current,raw,batches,run.evidence,unexpected)
                result=run.evidence['rung2']
                assert result['mutation_reused']
                old=json.loads((current/'evidence.json').read_text())
                assert old['sha256']==run.evidence['sha256']
                total+=len(result['rejected'])
        print('Verified fixed-vector mutation results',total)
