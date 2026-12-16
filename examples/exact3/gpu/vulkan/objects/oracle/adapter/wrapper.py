#!/usr/bin/env python3
"""Supply the generated crate only to the overlay's Vulkan compilation."""
import os
import sys
args = sys.argv[1:]
if "--crate-name" in args and args[args.index("--crate-name")+1]=="exact_gpu_vulkan":
    args.extend(["--extern","gv_objects_bridge="+os.environ["GV_OBJECTS_LIB"]])
args.extend(["-Ldependency="+os.environ["GV_OBJECTS_DIR"]])
os.execvp(args[0],args)
