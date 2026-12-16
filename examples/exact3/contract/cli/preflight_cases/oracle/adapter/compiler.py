#!/usr/bin/env python3
"""Link generated K bindings without editing the workspace manifest."""
import os, sys
from pathlib import Path

args = sys.argv[1:]
if "--crate-name" in args:
    name=args[args.index("--crate-name")+1]
    work=Path(os.environ["PF_BUILD"])
    args.extend(["-L","dependency="+str(work)])
    binding={"contract_syntax":"syntax_ffi","contract":"cli_k"}.get(name)
    if binding:
        args.extend(["--extern",f"{binding}={work}/lib{binding}.rlib"])
os.execvp(args[0],args)
