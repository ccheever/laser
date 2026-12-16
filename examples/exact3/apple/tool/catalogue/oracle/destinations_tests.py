"""Check all publication path spellings against the pinned Unix expressions."""
import os,shutil,json,subprocess
from pathlib import Path
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"destinations_vectors.jsonl"


def inputs():
    for base in [b"",b"/",b"/p",b"//",b".",b"..",b"./a",b".x",b".x.y",b"a",b"a.b.c",b"a.",b"/r/.x",b"//r/./a.b/.",
                 b"r//a//../",b"\xff",b"/p/./",b"/a/..x",b"/a/...",b"..x",b"..x/",b"/a/..x/.",b"..suffix",b"a.b/",b"/a/.",b"../..txt"]:
        for op in (1,3,7):
            yield op,base,b"1731234567890123456",b"909"
    for base in [b"",b"/",b"/a/",b"tmp",b"../out",b"/w//."]:
        for op in (2,4,5,8):
            yield op,base,b"child/a",b""
    for base,value in [(b"/",b"/x"),(b"/p",b"/p"),(b"/p/",b"/p2"),(b"a",b"a/././b//c/."),(b"./",b"./a/./b"),
                       (b"/x",b"//x/../f"),(b"/x",b"x/a"),(b"/x",b"/x/./"),(b"/x/y",b"/x/./y/t/../b//"),
                       (b"/x",b"/x/./\xff"),(b"x",b"./x/a"),(b"foo",b"foo/bar/../."),(b"",b"foo/."),(b"",b"/"),
                       (b"/x",b"/x/z/../.."),(b"/x",b"/x/y//z/"),(b"pp",b"pp/.../..x"),(b"/a/b",b"/a")]:
        yield 6,base,value,b""
    for op in (4,9,10,11):
        for a,b in [(b"",b""),(b"/a",b"/b"),(b"a",b"a"),(b"/x",b""),(b"k",b"key"),(b"key",b"k"),(b"key",b"\xff")]:
            yield op,a,b,b""


def harvest(work):
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    original=src[src.index("const SKELIOS:"):src.index("pub(super) fn root_manifest_input(")]
    for p in ['parent.join("publish.lock")','with_extension("building")','join(SKELIOS)',
              '.strip_prefix(root().join(SKELIOS))','with_extension(format!("private-{time}-{}"', 'pending.join("stamp")',
              'directory.file_name() != catalogue.key.as_str()']:
        assert p in src,p
    (work/"destinations_original.rs").write_text(original)
    shutil.copyfile(Path(__file__).with_name("destinations_reference.rs"),work/"destinations_reference.rs")
    subprocess.run(["rustc","--edition=2021","destinations_reference.rs","-o","destinations_reference"],cwd=work,check=True)
    rows=[]
    for op,a,b,c in inputs():
        out=subprocess.check_output([work/"destinations_reference",str(op),a,b,c],cwd=work,text=True).strip()
        rows.append(json.dumps([op,a.hex(),b.hex(),c.hex(),out]))
    return "".join(r+"\n" for r in rows)


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        op,a,b,c,out=json.loads(line)
        a,b,c=(literal(bytes.fromhex(x)) for x in (a,b,c))
        code=[f"pub fn test_at_destinations_{i}() -> bool:","\tfacets fuel"]
        if op==11:
            yield "\n".join(code)+f"\n\treturn at_publish_remove(name: {a}, key: {b})=={str(out=='1').lower()}\n"
            continue
        code.append("\tvar buf: FixedArray[u8,128]=fixed_new()")
        if op in (9,10):call=f"at_publish_stamp(local: {str(op==9).lower()}, key: {b}, edit dst: buf.as_mut_slice()"
        else:call=f"at_publish_path(role: {op}, base: {a}, value: {b}, pid: {c}, edit dst: buf.as_mut_slice()"
        if out.startswith("-"):code.append(f"\treturn {call})== {out}")
        else:
            want=bytes.fromhex(out)
            n=len(want)
            if n:
                code.extend([f"\tfor j in 0..<{n}:","\t\tbuf[j]=37",f"\t\tif {call}.take_mut(j))!={n} or buf[j]!=37: return false"])
            code.append(f"\treturn {call}.take_mut({n}))=={n} and buf.as_slice().eq_at(0,{literal(want)})")
        yield "\n".join(code)+"\n"
    yield '''pub fn test_at_destinations_unknown() -> bool:
	facets fuel
	var buf: FixedArray[u8,16]=fixed_new()
	for i in 0..<14:
		if i==0 or i>8:
			if at_publish_path(role: i, base: b"x", value: b"", pid: b"", edit dst: buf.as_mut_slice())!= -3: return false
	return true
'''
