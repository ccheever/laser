#!/usr/bin/env python3
"""Make the private ABI rlib visible even when Cargo reuses build-script output."""
import os,sys
args=sys.argv[1:]
work=os.environ["TIMER_LIB"]
if "--crate-name" in args:
    args+=["-L",work]
    if "--test" in args and sys.platform.startswith("linux"):
        args+=["-Cstrip=symbols"]
    if args[args.index("--crate-name")+1]=="exact_static_web":
        args+=["--extern","timer_k="+work+"/libtimer_k.rlib"]
os.execvp(args[0],args)
