from pathlib import Path
import os, sys, shutil, re
from lex import join
from check import laser, run, work, src

def library(name, body, prefix):
    (work/(name+".lsrk")).write_text(body)
    flags=["--symbol-prefix",prefix] if prefix else []
    report=run(laser,"build",name+".lsrk","--lean","--release","--target=native64",
               *flags,"--static-lib",f"lib{name}.a","--emit-abi","abi",log=name+".build")
    approved,total=map(int,re.search(r'(?:LEAN )?(\d+)/(\d+)(?: CheckIr sites approved|\))',report).groups())
    return {"approved": approved,"residual": total-approved}

def providers():
    syntax=src.parents[1]/"syntax"
    publish=src.parent/"publish"
    sys.path.insert(0,str(publish/"oracle"))
    import seams
    from join import source
    results={}
    results['syntax']=library("syntax",join(src)+(syntax/"oracle/adapter/view.lsrk").read_text(),"pf_lex_")
    results['publisher']=library("publisher",source(publish),"pf_publish_")
    seams.stage(publish,work)
    results['publish_seams']=library("publish_seams",(work/"publish_seams.lsrk").read_text(),"pf_seam_")
    shutil.copyfile(src.parent/"shared/compile_call.lsrk",work/"compile_call.lsrk")
    results["turn"]=library("turn",(src/"turn.lsrk").read_text(),"pf_turn_")
    results["order"]=library("order",(src/"order.lsrk").read_text(),"pf_order_")
    return results

if __name__=="__main__":
    print(providers())
