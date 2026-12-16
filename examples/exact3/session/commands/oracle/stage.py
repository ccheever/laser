"""Use the published sources.order for individual and combined checks."""
from pathlib import Path
import shutil


def stage(dest,mode=None,report=None):
    imports=[]
    body=[]
    for line in Path("sources.order").read_text().splitlines():
        p=Path(line)
        if p.parts[0]=="vendor":
            sibling=Path("../..")/p.parent.name
            if p.parent.name=="api":
                peer=Path("../api")/p.name
                if peer.is_file():
                    assert p.read_bytes()==peer.read_bytes()
                if p.name=="record.lsrk": commit_provider(dest)
                continue
            if p==Path("vendor/model/verdict.lsrk"):
                peer=sibling/p.name
                if peer.is_file():
                    assert p.read_bytes()==peer.read_bytes()
                shutil.copyfile(p,dest/p.name)
                continue
            if p==Path("vendor/model/tags.lsrk"):
                peer=sibling/p.name
                if peer.is_file():
                    assert p.read_bytes()==peer.read_bytes()
                table,=[r for r in p.read_text().splitlines(keepends=True) if r.startswith("const MODEL_VERDICTS:")]
                body.append(table)
                fixes,=[r for r in p.read_text().splitlines(keepends=True) if r.startswith("const MODEL_FIXES:")]
                body.append(fixes)
                continue
            peer=sibling/("snapshot/007" if p.parent.name=="base" else "shared")/p.name
            if peer.is_file():
                assert p.read_bytes()==peer.read_bytes(),p
            shutil.copyfile(p,dest/p.name)
            continue
        for line in p.read_text().splitlines(keepends=True):
            if line.startswith("from "):
                if line not in imports:
                    imports.append(line)
            else:
                body.append(line)
    return "".join(imports+body)


def commit_provider(dest):
    """The API commit formatter uses three private helpers from base JSON."""
    base=Path("vendor/base/json.lsrk").read_text()
    record=Path("vendor/api/record.lsrk").read_text()
    cursor=Path("vendor/api/json.lsrk").read_text()
    def function(src,name):
        begin=src.index("fn "+name+"(")
        end=src.index("\n\n",begin)
        return src[begin:end]+"\n"
    contents=['from "text.lsrk" import base_scalar\n','from "radix.lsrk" import base_hex4_strict\n']
    contents.extend(line for line in base.splitlines(keepends=True) if line.startswith("const BASE_JSON_HEX:"))
    contents.extend(function(base,name) for name in ("base_unit","base_escape","base_space"))
    contents.extend([cursor,"\n",function(record,"sa_commit"),'''
pub fn ses_cli_commit_text(commit: Slice[u8], edit dst: Slice[u8], at: u32) -> u32:
	facets no_gc, fuel
	return sa_commit(s: commit,obj: 0,edit dst:,at:)
'''])
    (dest/"commit_text.lsrk").write_text("".join(contents))
