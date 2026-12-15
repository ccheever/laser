#!/usr/bin/env python3
import os,sys
args=sys.argv[1:]
library=os.environ["REGION_LIBRARY"]
args.extend(["-L","dependency="+library])
if "exact_static_web" in args:
    args.extend(["--extern","regions_k="+library+"/libregions_k.rlib"])
os.execvp(args[0],args)
