"""Check the rows assignment against the shared inventory and the Rust pin."""
import csv,os
from pathlib import Path

def read(path,delimiter='\t'):
    with open(path) as source:
        return list(csv.DictReader(source,delimiter=delimiter))

def check():
    rust=Path(os.environ['RUST_TREE'])
    inventory={row['rust_path']:row for row in read('../inventory.tsv')}
    group,=[row for row in read('../GROUPS.tsv') if row['group']=='rows']
    pending=set(group['paths'].split(','))
    rows=read('coverage.csv',',')
    for row in rows:
        path=row['rust_path']
        pending.remove(path)
        assert inventory[path]['kind']==row['kind']
        assert inventory[path]['rust_lines']==row['rust_lines']
        assert len((rust/path).read_bytes().splitlines())==int(row['rust_lines']),path
        for file in row['k_paths'].split(';'):
            assert Path(file).is_file(),file
    assert not pending,pending
    print(len(rows))

if __name__=='__main__':
    os.chdir(Path(__file__).resolve().parents[1])
    check()
