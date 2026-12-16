"""Generate paged K replays from the pinned Rust outputs."""
from pathlib import Path
import json
from replay import literal

def stream_tests():
    print(Path("oracle/stream.lsrk").read_text())
    for i,line in enumerate(Path("oracle/stream.txt").read_text().splitlines()):
        op,*fields=json.loads(line)
        print(f"pub fn test_web_chunks_stream_{op}_{i}() -> bool:")
        if op=="hash":
            data,url,plain=fields
            print(f"\tlet data={literal(data.encode())}")
            print(f"\treturn web_chunks_check_hash(data:, expected: {literal(url.encode())}, url: 1) and web_chunks_check_hash(data:, expected: {literal(plain.encode())}, url: 0)")
            continue
        if op=="html":
            data,result=fields
            store=data.encode()
            rows=[x for pair in result.get("Ok",[]) for x in pair]
        else:
            mode,flags,scripts,styles,origins,result=fields
            store=b""
            rows=[]
            for word in scripts+styles+origins:
                rows.extend([len(store),len(word.encode())])
                store+=word.encode()
        print(f"\tlet store={literal(store)}")
        print(f"\tvar row: FixedArray[u32,{max(1,len(rows))}]=fixed_new()")
        for j,v in enumerate(rows):
            print(f"\trow[{j}]={v}")
        print(f"\tlet rows=row.as_slice().take({len(rows)})")
        if op=="html":
            print(f"\tlet error={literal(result.get('Err','').encode())}")
            print("\treturn web_chunks_check_html(s: store, spans: rows, error:, window: 24) and web_chunks_check_html(s: store, spans: rows, error:, window: 39)")
        else:
            print(f"\tlet expected={literal(result.get('Ok','').encode())}")
            error={None:0,"InvalidDigest":-4,"InvalidFrameOrigin":-5}[result.get("Err")]
            call=f"web_chunks_check_header(mode: {mode}, flags: {flags}, scripts: {len(scripts)}, styles: {len(styles)}, origins: {len(origins)}, store:, rows:, expected:, error: {error}, capacity: "
            print(f"\treturn {call}17) and {call}0)")
