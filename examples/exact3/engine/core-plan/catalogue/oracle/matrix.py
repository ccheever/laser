"""Cross-check every ordered table projection exported by the native bridge."""
import ast
import os
import re
import shutil
import subprocess
from pathlib import Path


def emit(work, run):
    shutil.copy(Path("oracle/adapter/constants.rs"), work)
    run(2, "rustc", "--edition=2021", "constants.rs", "-L", "abi",
        "-lstatic=catalogue", "-o", "matrix")
    return work / "matrix"


def contents(source, name):
    declaration = source.split("const " + name + ":", 1)[1]
    return declaration.split("=", 1)[1].split("&[", 1)[1].split("];", 1)[0]


def array(source, name):
    # These schema words are ASCII and use the same tuple syntax as Python.
    return ast.literal_eval("[" + contents(source, name) + "]")


def expressions(original,name):
    return re.findall(r'^\("([^"]+)", (.*)\),',contents(original,name),re.M)


def lowerings(original,work,out,run,args,cargo):
    probe=(work/"harvest.rs").read_text().replace("fn main() {","fn vectors() {")
    probe+="""
fn main() {
    for entries in [support::SUPPORT,support::LIST_SUPPORT] {
        for &(name,rule) in entries { println!("{name}\\t{}",lower(Some(rule))); }
    }
}
"""
    (work/"lowerings.rs").write_text(probe)
    run(2,"rustc","--edition=2021",*args,"lowerings.rs","-o","lowerings",
        env=dict(cargo,OUT_DIR=str(out)))
    values=run(2,"./lowerings").splitlines()
    expected=expressions(original,"SUPPORT")+expressions(original,"LIST_SUPPORT")
    assert len(values)==len(expected) and expected
    packed={}
    for (name,expr),result in zip(expected,values):
        key,value=result.split("\t")
        assert key==name and packed.setdefault(expr,int(value))==int(value)
    return packed


def compare(program,mask,original,packed):
    actual=subprocess.check_output([program,str(mask),"false","false","false"],text=True,
        env=dict(os.environ, CP_CHECK_TABLES="1"))
    total=0
    def check(name,rows,generated):
        nonlocal total
        assert rows==generated,(mask,name,len(rows),len(generated),
            next(((a,b) for a,b in zip(rows,generated) if a!=b),None))
        total+=len(rows)
    for name in ("NODES","PROPS","STYLES","ROLES","STATES","PAGE_TABLES","KEYBOARDS"):
        rows=array(original,name) if "const "+name+":" in original else []
        check(name,rows,array(actual,name))
    for name in ("SUPPORT","LIST_SUPPORT"):
        entries=[(key,packed[expr]) for key,expr in expressions(original,name)]
        emitted=re.findall(r'^\("([^"]+)",crate::support::decode\((\d+)\)\),', contents(actual,name),re.M)
        check(name,entries,[(key,int(v)) for key,v in emitted])
    def table(group):
        return ast.literal_eval(actual.split(f"// table {group} ")[1].splitlines()[0])
    check("UNREAD",array(original,"UNREAD"),table(9))
    check("MUTATION_WORK",array(original,"MUTATION_WORK"),[k for k,_,_ in table(8)])
    check("CARRIED",array(original,"CARRIED"),[(k,v) for _,k,v in table(19)])
    reader=original.split("fn native_reader(")[1].split("_ =>")[0]
    expected=sorted((int(i),int(v)) for i,v in re.findall(r"^(\d+) => (\d+),",reader,re.M))
    check("READERS",expected,[(k,v) for _,k,v in table(20)])
    def guards(s):
        return re.findall(r"\((\d+),\s*exact_plan::Stdlib::(\w+)\)", contents(s,"GUARD_CALLS"))
    check("GUARD_CALLS",guards(original),guards(actual))
    for item in ["PLAIN_TEXT_NONE","UNREAD_ROWS","VISIBILITY_ID","VISIBILITY_KEY","ROOT_FONT_COMMAND","ROOT_FONT_KEY"]:
        def value(s):
            return s.split("const "+item+":")[1].split("=",1)[1].split(";",1)[0].strip()
        assert value(original)==value(actual),(mask,item)
    return total
