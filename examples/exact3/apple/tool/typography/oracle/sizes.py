import json
from pathlib import Path
from replay import lit

def capture(work,tests,args,run):
    src=(tests/"typography/ink.rs").read_text()
    block=src[src.index('if row["dynamic"] == true'):src.index('            failed\n')]
    assert 'sizes.borrow().len(),\n        2,' in src
    (work/"size_check.inc").write_text(block)
    (work/"sizes.rs").write_bytes(Path("oracle/sizes.rs").read_bytes())
    run(args+["sizes.rs","-o","sizes"])
    return run(["./sizes"])

def cases(rows):
    tests=[]
    for i,(data,expected,key) in enumerate(rows):
        body=f"at_typography_two_sizes(rows: {lit(data)})=={str(expected).lower()}"
        if key is not None and len(data)==18:
            body+=f" and at_typography_size_key(bits: {int.from_bytes(bytes.fromhex(data[2:]),'little')})=={key}"
        tests.append(f"pub fn test_at_typography_size_{i}() -> bool:\n\tfacets fuel\n\treturn "+body+"\n")
    pair=rows[1][0]
    for i,bad in enumerate(["00","040000000000000000","03000000000000f07f","03000000000000f87f"]):
        # After two distinct keys, a third key masks a missing finite check.
        prefix=pair if i<2 else pair[:18]
        tests.append(f"pub fn test_at_typography_bad_size_{i}() -> bool:\n\tfacets fuel\n\treturn not at_typography_two_sizes(rows: {lit(prefix+bad)})\n")
    return "\n".join(tests)
