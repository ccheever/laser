"""Log the first native call per generated binding per process in scratch."""
import os, re

def observe(work):
    # Instrument the generated host binding after compiling the constant
    # generator. The K library and every original test remain unchanged.
    path=work/'abi/web.rs'
    calls=work/'native-calls.txt'
    calls.write_text('')
    os.environ['WEB_CALLS']=str(calls)
    def insert(match):
        name=match[1]
        return match[0]+'''
    #[cfg(not(target_arch="wasm32"))]
    {
        use std::io::Write;
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| {
            let path=std::env::var_os("WEB_CALLS").unwrap();
            let mut file=std::fs::OpenOptions::new().append(true).open(path).unwrap();
            file.write_all(b"'''+name+'''\\n").unwrap();
        });
    }'''
    src,count=re.subn(r'^pub fn (gw_\w+)\(.*?\{\s*$',insert,path.read_text(),flags=re.M)
    assert count>0
    bound=work/'observed.rs'
    bound.write_text(src)
    return bound

def report(work,source):
    calls=set((work/'native-calls.txt').read_text().splitlines())
    exported=set(re.findall(r'@export_abi\npub fn (gw_\w+)\(',source))
    assert calls and calls <= exported
    return dict(native_runtime=sorted(calls),outside_native_trace=sorted(exported-calls))

def coverage(root, reference):
    import csv
    from pathlib import Path
    with open('coverage.csv', newline='') as stream:
        rows=list(csv.DictReader(stream))
    files={r["rust_path"] for r in rows}
    assert len(files)==len(rows)
    for row in rows:
        path=reference/row["rust_path"]
        assert path.read_bytes().count(b'\n')==int(row['rust_lines']),path
        if row['kind']=='test':
            assert row['status']=='replayed'
        assert all(Path(k).is_file() for k in row['k_paths'].split())
    # Sibling groups are independent. Compare paths when running in a full tree.
    for table in root.rglob('coverage.csv'):
        if table.resolve()==Path("coverage.csv").resolve(): continue
        with table.open(newline='') as stream:
            for row in csv.DictReader(stream):
                assert row.get("rust_path") not in files,(table,row)
    return dict(files=len(rows),lines=sum(int(r['rust_lines']) for r in rows))
