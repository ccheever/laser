"""Assemble the same dependency graph for standalone and joined builds."""
from pathlib import Path
import shutil


def stage(dest,mode,report):
    for f in sorted(Path("vendor/base").glob("*.lsrk")):
        if mode!="replay":
            snap=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert f.read_bytes()==(snap/f.name).read_bytes(), f
            report.setdefault("base",{})[f.name]=snap.name
            print(f.name,"matches base",snap.name,flush=True)
        shutil.copyfile(f,dest/f.name)
    files=["shared","lex/lib","lex/text","lex/debug_ranges","lex/type_display","lex/grammar_table","members/tool","members/test_steps"]
    imports='from "number.lsrk" import base_digits\nfrom "text.lsrk" import base_compare, base_scalar, base_validate, base_encode_scalar\nfrom "radix.lsrk" import base_nibble\n'
    contract=imports
    for name in files:
        f=Path("vendor/contract/syntax")/(name+".lsrk")
        if mode!="replay":
            assert f.read_bytes()==(Path("../..")/f.relative_to("vendor")).read_bytes(),f
        contract+=f.read_text()+"\n"
    (dest/"cs.lsrk").write_text(contract+Path("debug.lsrk").read_text())
    source='from "number.lsrk" import base_digits, base_integer\nfrom "text.lsrk" import base_compare, base_validate\nfrom "cs.lsrk" import cs_failure_line, ses_debug_word, ses_debug_byte\nfrom "json.lsrk" import base_unquote\nfrom "pull.lsrk" import base_pull\n'
    headers=[]
    bodies=[]
    for name in Path("sources.order").read_text().splitlines():
        for line in Path(name).read_text().splitlines():
            if line.startswith('from "'):
                module=line.split('"')[1]
                path=Path("../types.lsrk") if module=="types.lsrk" else Path("../shared",module)
                shutil.copyfile(path,dest/module)
                headers.append(line)
            else:
                bodies.append(line)
    source+="\n".join(headers+bodies)+"\n"
    return source
