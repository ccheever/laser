#!/usr/bin/env python3
"""Pass the generated library and the caller's actual integer overflow mode."""
import os, sys, subprocess

def checked(args):
    # rustc defaults to its effective debug-assertions setting only
    # when no overflow-checks option was given. Last option wins.
    opts=[]
    it=iter(args)
    for arg in it:
        if arg=='-C': opts.append(next(it))
        elif arg.startswith('-C'): opts.append(arg[2:])
        elif arg=='-O': opts.append('opt-level=2')
    flags=[x for x in opts if x.split('=')[0]=='overflow-checks']
    if flags:
        return flags[-1].partition('=')[2] not in ('no','off','false','n','0')
    relevant=['-C'+x for x in opts if x.split('=')[0] in ('opt-level','debug-assertions')]
    return 'debug_assertions' in subprocess.check_output([args[0],'--print','cfg',*relevant],text=True).splitlines()

if __name__=='__main__':
    args=sys.argv[1:]
    if '--crate-name' in args:
        args+=['-L','dependency='+os.environ['DESIGN_LIB']]
        if args[args.index('--crate-name')+1]=='contract_lower':
            args+=['--extern','design_ffi='+os.environ['DESIGN_LIB']+'/libdesign_ffi.rlib',
                   '--check-cfg','cfg(design_checked)']
            if checked(args): args+=['--cfg','design_checked']
    os.execv(args[0],args)
