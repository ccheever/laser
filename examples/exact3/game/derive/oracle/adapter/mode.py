#!/usr/bin/env python3
"""Expose rustc's overflow setting to the proc macro on stable Rust."""
import os,sys

def mode_flags(args):
    # rustc accepts both -Ckey=value and -C key=value. The last wins.
    # When omitted rustc itself defaults to the debug-assertions setting.
    mode=[]
    for i,arg in enumerate(args):
        if arg=="-C": arg="-C"+args[i+1]
        key,_,value=arg.partition("=")
        if key.replace("_","-")=="-Coverflow-checks":
            assert value in ("","yes","y","on","true","no","n","off","false"),arg
            mode=["--cfg","gdr_wrap" if value in ("no","n","off","false") else "gdr_check"]
    return mode

if __name__=="__main__":
    exe,*args=sys.argv[1:]
    if "--crate-name" in args and args[args.index("--crate-name")+1]=="exact_game_derive":
        args+=mode_flags(args)
    os.execvp(exe,[exe,*args])
