#!/usr/bin/env python3
import os,sys
args=sys.argv[1:]
if '--crate-name' in args and args[args.index('--crate-name')+1]=='exact_gpu_painter':
    args.extend(['--extern','gp_k='+os.environ['S']+'/libgp_k.rlib'])
    args.extend(["--extern","gp_exgl="+os.environ["S"]+"/libgp_exgl.rlib"])
    args.extend(["--extern","gp_engine="+os.environ["S"]+"/libgp_engine.rlib"])
    args.extend(["--extern","gp_copy="+os.environ["S"]+"/libgp_copy.rlib"])
    args.extend(["--extern","gp_driver="+os.environ["S"]+"/libgp_driver.rlib"])
args.extend(["-L", "dependency="+os.environ["S"]])
os.execvp(args[0],args)
