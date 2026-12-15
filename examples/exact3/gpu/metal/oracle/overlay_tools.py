"""Production-only edits to the temporary Cargo workspace."""
from pathlib import Path


def replace(path, old, new, count=1):
    text=path.read_text()
    assert text.count(old)==count,(path,old)
    path.write_text(text.replace(old,new))


def section(path, begin, end, body):
    text=path.read_text()
    assert text.count(begin)==1,begin
    a=text.index(begin)
    b=text.index(end,a)
    path.write_text(text[:a]+body+"\n"+text[b:])


def binding(group):
    return ('\n#[allow(unsafe_code, unused_imports, dead_code)]\nmod gm_'+group+
            ' {\n    include!(concat!(env!("GM_WORK"), "/abi/gm_'+group+'.rs"));\n}\n')


def controls(tree,cargo,run,group,cases):
    refused=[]
    for i,(file,anchor,early,target,name) in enumerate(cases):
        path=tree/"metal/src"/file
        original=path.read_text()
        try:
            replace(path,anchor,early+"\n"+anchor)
            args=["--lib"] if target=="lib" else ["--test",target]
            output=run(cargo(tree,*args,name),f"{group}-skip-{i}.log",expected_failure=True)
            assert name+" ... FAILED" in output,name
            refused.append(group+": "+name)
        finally:
            path.write_text(original)
    return refused
