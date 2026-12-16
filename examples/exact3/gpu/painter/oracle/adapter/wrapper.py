#!/usr/bin/env python3
import os,sys

# Stable rustc does not expose cfg(overflow_checks). The default follows
# debug assertions, but Cargo can override it for either profile.
def overflow_cfg(args):
    opts=['--check-cfg=cfg(painter_overflow_checks)','--check-cfg=cfg(painter_wrapping)']
    mode=None
    for i,arg in enumerate(args):
        flag=args[i+1] if arg=='-C' else arg.removeprefix('-C')
        if flag.split('=')[0].replace('_','-')=='overflow-checks':
            mode=flag.partition('=')[2] or 'on'
    if mode is not None:
        opts+=['--cfg','painter_wrapping' if mode in ('no','off','n','false','0') else 'painter_overflow_checks']
    return opts

if __name__=='__main__':
    args=sys.argv[1:]
    if '--crate-name' in args and args[args.index('--crate-name')+1]=='exact_gpu_painter':
        args.extend(overflow_cfg(args))
        args.extend(['--extern','gp_k='+os.environ['S']+'/libgp_k.rlib'])
        args.extend(["--extern","gp_exgl="+os.environ["S"]+"/libgp_exgl.rlib"])
        args.extend(["--extern","gp_engine="+os.environ["S"]+"/libgp_engine.rlib"])
        args.extend(["--extern","gp_copy="+os.environ["S"]+"/libgp_copy.rlib"])
        args.extend(["--extern","gp_driver="+os.environ["S"]+"/libgp_driver.rlib"])
    args.extend(["-L", "dependency="+os.environ["S"]])
    os.execvp(args[0],args)
