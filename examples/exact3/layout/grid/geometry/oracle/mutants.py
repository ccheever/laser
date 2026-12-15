from pathlib import Path
import re

def check(run,laser,work,source,rows=None):
    refused=[]
    survivors=[]
    src=work/"mutant.lsrk"
    module=work/"mutant.wasm"
    prod=source()
    start=prod.index('const GD_CONTENT_START:')
    end=prod.index('fn gd_read_sides(')
    code=prod[start:end]
    rows=rows or Path("oracle/mutations.tsv").read_text().splitlines()
    for i,line in enumerate(rows):
        tag,old,new=line.split("\t")
        old=old.replace("\\n","\n").replace("\\t","\t")
        new=new.replace("\\n","\n").replace("\\t","\t")
        assert code.count(old)==1,(line,code.count(old))
        src.write_text(prod[:start]+code.replace(old,new)+prod[end:])
        run(laser,"build",src,"--target=wasm32","--lean","--release","-o",module)
        log=run("node","oracle/wasm.mjs",module,work/"vectors.bin",tag)
        if "mismatch" not in log:
            survivors.append(line)
            print("SURVIVED",line,flush=True)
        else:
            assert re.search(r'mismatch \d+ \d+',log),log
            refused.append(dict(seed=line,vector=int(log.split("mismatch ")[1].split()[0])))
            print("Refused",i+1,old,flush=True)
    assert not survivors,survivors
    return refused
