#!/usr/bin/env python3
import os,sys
args=sys.argv[1:]
if "--crate-name" in args and args[args.index("--crate-name")+1] in ("exact_sdui_server","sdui_demo_server"):
    args.extend(["--extern","ss_bindings="+os.environ["SS_BINDINGS"]])
args.append("-Ldependency="+os.path.dirname(os.environ["SS_BINDINGS"]))
os.execv(args[0],args)
