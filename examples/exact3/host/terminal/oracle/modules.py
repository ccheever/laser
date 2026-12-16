"""Use the sibling record for complete builds. Inline it for focused source mutations."""
from pathlib import Path

key_import='from "shared.lsrk" import TermKey\n'
shared=Path("shared.lsrk").read_text()

def local(code):
    return code.replace(key_import,"")

def native(code,work):
    (work/"shared.lsrk").write_text(shared)
    assert code.count(shared)==1
    return key_import+code.replace(shared,"")
