#!/usr/bin/env python3
import os
import sys
lib=os.environ["WEB_CHUNKS_LIB"]
cmd=sys.argv[1:]+["-L","dependency="+lib]
if "--test" in cmd:
    cmd.append("-Cstrip=symbols")
if "exact_static_web" in cmd:
    cmd.extend(["--extern","chunks="+lib+"/libchunks.rlib"])
os.execvp(cmd[0],cmd)
