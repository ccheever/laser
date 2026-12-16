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

def externs(root):
    return [arg for name in ('gp_k','gp_exgl','gp_engine','gp_copy','gp_driver')
            for arg in ('--extern',name+'='+os.path.join(root,'lib'+name+'.rlib'))]

if __name__=='__main__':
    args=sys.argv[1:]
    if '--crate-name' in args and args[args.index('--crate-name')+1]=='exact_gpu_painter':
        args.extend(overflow_cfg(args))
        args.extend(externs(os.environ['S']))
    args.extend(["-L", "dependency="+os.environ["S"]])
    os.execvp(args[0],args)
