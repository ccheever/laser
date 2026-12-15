#!/usr/bin/env python3
"""Link generated bindings separately so forbid(unsafe_code) stays in force."""
import os,sys
args=sys.argv[1:]
if "--crate-name" in args:
    path=os.environ["DELIVERY_LIB"]
    args+=["-Ldependency="+path]
    if args[args.index("--crate-name")+1] in ("exact_delivery","exact_trust"):
        args+=["--extern","delivery_k="+path+"/libdelivery_k.rlib"]
os.execvp(args[0],args)
