"""Run K tests in kmutate's copy with the lead's immutable providers."""
from pathlib import Path
import os, sys, subprocess, json
import run as replay
root=Path(os.environ["KS_STYLE_DIR"])
sys.path.insert(0,str(root/"oracle"))
from focus import focus
from test_report import complete
replay.root=root
unit=sys.argv[1]
tests={"profiles":"profile","holders":"holder","registry":"registry","marks":"visit"}.get(unit)
fixture=Path("oracle/"+tests+"_tests.lsrk").read_text() if tests else replay.tests(True)
if unit=="registry": fixture+=Path("oracle/pressure.lsrk").read_text()
if unit=="marks":
    # Every reference StyleId, including codecs that hold no colors.
    rows=[bytes.fromhex(line.split()[1]) for line in Path("oracle/vectors.txt").read_text().splitlines()]
    cases=[row for row in rows if row[0]==6]
    assert cases
    fixture+="\n@export_abi\nfn test_ks_visit_codecs() -> bool:\n"
    for row in cases:
        codec=int.from_bytes(row[16:24],"little")
        fixture+=f"\tif ks_style_coloured({codec})!={str(bool(row[4])).lower()}: return false\n"
    fixture+="\treturn true\n"
if unit in ("color_parse","profiled","table","reclaim"):
    # Keep the original comparisons and drop unrelated parser providers.
    from focus import decl
    text = Path("oracle/replay.lsrk").read_text()
    spans = list(decl.finditer(text))
    parts = {m[1]:text[m.start():spans[i+1].start() if i+1<len(spans) else len(text)] for i,m in enumerate(spans)}
    row=parts["ks_replay_color_row"]
    head=row[:row.index("\tif mode<2:")]
    cases=[bytes.fromhex(line.split()[1]) for line in Path("oracle/vectors.txt").read_text().splitlines()]
    fixture=parts["ks_replay_colors"]
    if unit=="color_parse":
        modes=(0,1,5)
        fixture+=row[:row.index("\tif mode==6:")]+"\treturn false\n"
    elif unit=="profiled":
        modes=(4,8,9)
        fixture+=parts["KS_COLOR_DECLS"]+head+row[row.index("\tif mode==8:"):row.index("\telse:\n\t\tlet n=ks_wide_parse")]+row[row.index("\tfor i in 0..<14:"):]
        caps=parts["test_ks_color_caps"]
        fixture+=caps[:caps.index("\tif ks_wide_parse")]+"\treturn true\n"+parts["test_ks_profile_empty_declaration"]
    else:
        modes=(7,10)
        fixture+=head+row[row.index("\tif mode==7:"):row.index("\tif mode==8:")]+"\treturn false\n"
        for name in ("ks_replay_color_sweep","ks_replay_table_full","test_ks_wide_mark_limits","test_ks_wide_batch_limits","test_ks_wide_table_edges"):
            fixture+=parts[name]
    rows=[r for r in cases if r[0] in modes]
    assert rows
    for start in range(0,len(rows),24):
        data="".join("\\x%02x"%b for b in b"".join(rows[start:start+24]))
        fixture+=f'\n@export_abi\nfn test_ks_unit_{start}() -> bool:\n\tfacets fuel\n\treturn ks_replay_colors(b"{data}")\n'
    tests=True
original=root/"colors"/(unit+".lsrk")
body=replay.code()
from row_sweep import stripped
text=stripped(original)
assert body.count(text)==1
if tests:
    body=focus(body,text,fixture)
path=Path(os.environ["KMUTATE_ROOT"])/"trial.lsrk"
path.write_text(body.replace(text,stripped(Path(unit+".lsrk")))+"\n"+fixture)
r=subprocess.run([os.environ["LASER"],"test",path,"--json"],text=True,capture_output=True)
if r.returncode:
    print(r.stdout[:1500],r.stderr[:1000])
    sys.exit(1)
complete(json.loads(r.stdout),[path])
