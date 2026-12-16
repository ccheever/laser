"""Compare the raw Unix environment loan with catalogue::declared."""
import json
import os
from pathlib import Path
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"hourly_vectors.jsonl"


def inputs():
    yield None, "cache:apple-device"
    for data, name in [
        (b"", ""), (b" ", ""), (b"  a ", ""), (b"a", "a"), (b"x", "a"),
        (b" a", "a"), (b" a", " a"), (b"a b", "a b"), (b"a b", "b"), (b"a b", "a"), (b"aa", "a"),
        (b"aa a bb", "a"), (b" a b ", "b"), (b"a a", "a"), (b"a", "aa"),
        (b"cache:apple-device cache:apple-simulator","cache:apple-simulator"),
        (b"cache:apple-deviceX","cache:apple-device"),
        (b"x cache:apple-device z","cache:apple-device"),
        (b"\xff a", "a"), (b"a \xff","a"), (b"a \xe2\x80", "a"),
        (b"a\x1fb", "b"), ("a\u200bb".encode(), "b"), ("a\ufeffb".encode(),"b"),
        ("猫🙃 cat".encode(), "猫🙃"), ("cat 猫🙃".encode(), "猫🙃"),
        ("🙂\u3000cat\u3000end".encode(),"cat"), ("猫咪".encode(),"咪"),
    ]:
        yield data,name
    for n in [9,10,11,12,13,32,0x85,0xa0,0x1680,*range(0x2000,0x200b),0x2028,0x2029,0x202f,0x205f,0x3000]:
        yield ("α"+chr(n)+"β").encode(),"β"


def harvest(work):
    text=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    start=text.index("pub(super) fn declared(")
    code=text[start:text.index("\n}",start)+2]
    (work/"hourly_reference.rs").write_text("mod catalogue {\n"+code+"\n}\n"+
        'fn main(){println!("{}",catalogue::declared(&std::env::args().nth(1).unwrap()));}\n')
    subprocess.run(["rustc","--edition=2021","hourly_reference.rs","-o","hourly_reference"],cwd=work,check=True)
    rows=[]
    for data,name in inputs():
        env=os.environb.copy()
        key=b"EXACT_HOURLY_PREBUILT"
        if data is None:
            env.pop(key,None)
        else:
            env[key]=data
        answer=subprocess.check_output([work/"hourly_reference",name],cwd=work,env=env).strip()
        assert answer in (b"true",b"false")
        rows.append(json.dumps(dict(data=None if data is None else data.hex(),name=name,declared=answer==b"true")))
    return "\n".join(rows)+"\n"


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        row=json.loads(line)
        data=literal(bytes.fromhex(row["data"] or ""))
        name=literal(row["name"].encode())
        want=str(row["declared"]).lower()
        yield f"pub fn test_at_hourly_{i}() -> bool:\n\tfacets fuel\n\treturn at_catalogue_hourly_declared(names: {data}, name: {name})=={want}\n"

