"""Check historical samples without invoking kmutate, Cargo or Git."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def inputs(root):
    # Include the whole joining context, even when a fast driver used a subset.
    files=set()
    for path in ('join','../base/join','../base/data.join','../events/join'):
        manifest=root/path
        files.add(manifest)
        base=root/'..' if path.startswith('../base/') else manifest.parent
        for part in manifest.read_text().splitlines():
            if part and not part.startswith('#'):
                files.add(base/part)
    for pattern in ('oracle/*.tsv','oracle/*.lsrk','vendor/**/*.lsrk'):
        files.update(root.glob(pattern))
    driver=(root/'oracle/join.py').read_text()
    for path in (root/'..'/'shared').glob('*.lsrk'):
        if path.name in driver:
            files.add(path)
    for path in ('oracle/mutant.sh','oracle/mutate.sh','oracle/imports.sh','oracle/pilot.rs',
                 'oracle/pilot.sh','oracle/link.py','oracle/join.py','oracle/replay.py',
                 'oracle/routes.py','oracle/limits.py','oracle/writers.py','oracle/messages.py',
                 'oracle/reduced.py','../oracle/base/loadcontent_provider.py','../oracle/base/identity_provider.py',
                 '../oracle/base/roots_provider.py','../oracle/base/describe_provider.py','../oracle/base/listing_provider.py',
                 '../history/types.lsrk','../history/control.lsrk','../history/checkpoints.lsrk','../schema/registry.lsrk',
                 '../content/authoring.lsrk','../content/display.lsrk','../shared/describe_test.lsrk',
                 '../shared/listing_test.lsrk','../shared/adopted_test.lsrk',
                 '../oracle/base/maker_provider.py','../oracle/base/seal_provider.py',
                 '../content/content.lsrk','../content/command_value.lsrk','../content/look_rows.lsrk',
                 '../oracle/shared.py','../oracle/base/shape.py','../oracle/base/wire_provider.py',
                 '../history/vendor/game/data/wire.lsrk','../tree/index_types.lsrk',
                 '../tree/vendor/game/data/index.lsrk','../vendor/game/data/text.lsrk',
                 '../delivery/reader.lsrk','../delivery/vendor/game/data/codec.lsrk'):
        if (root/path).is_file():
            files.add(root/path)
    return {str(p.relative_to(root)):digest(p) for p in sorted(files)}


def check(pin):
    record=json.loads(Path('mutation-inputs.json').read_text())
    assert pin==record['checkout_pin'], 'compiler pin changed'
    current=inputs(Path('.'))
    expected=record['inputs']
    assert expected==current, sorted(k for k in current.keys()|expected.keys() if current.get(k)!=expected.get(k))
    assert record['explanations']==digest('mutation-survivors.tsv')
    known=set()
    for line in Path('mutation-survivors.tsv').read_text().splitlines()[1:]:
        file,num,old,new,why=line.split('\t')
        assert why.strip()
        known.add((file,num,old,new))
    survivors=[]
    counts=Counter()
    for table,meta in record['samples'].items():
        assert digest(table)==meta['sha256']
        # A previous compiler or join stays attached to its own sample.
        snapshot={**current,**meta['historical_inputs']}
        historical={k:v for k,v in snapshot.items() if v is not None}
        assert fingerprint(historical,meta['pin'])==meta['fingerprint']
        for line in Path(table).read_text().splitlines()[1:]:
            path,num,_,old,new,result,_,src=line.split('\t',7)
            replacement=meta.get('superseded',{}).get(path)
            if replacement:
                # The original table remains immutable and hash-checked.
                # Require the entire replacement sample, not a combination.
                assert replacement!=table and replacement in record['samples']
                fresh=Path(replacement).read_text().splitlines()[1:]
                assert sum(row.split('\t')[0]==path for row in fresh)==40
                assert path not in record['samples'][replacement].get('superseded',{})
                continue
            assert historical[path]==current[path],path
            assert Path(path).read_text().splitlines()[int(num)-1].strip()==src,(path,num)
            assert result in ('refused','SURVIVED')
            if result=='SURVIVED':
                survivors.append((path,num,old,new))
            counts[path]+=1
    assert set(survivors)<=known, set(survivors)-known
    required={p for p in Path('join').read_text().splitlines() if 'fn ' in Path(p).read_text()}
    assert required==counts.keys() and max(counts.values())<=40
    print(f'Historical samples verified for {len(counts)} files, {sum(counts.values())} edits, {len(survivors)} equivalences')


def fingerprint(files,pin):
    return hashlib.sha256(json.dumps([pin,files],sort_keys=True).encode()).hexdigest()


if __name__=='__main__':
    check(sys.argv[1])
