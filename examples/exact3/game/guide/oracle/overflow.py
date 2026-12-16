"""Compare the actual arithmetic settings, independently of debug assertions."""
from pathlib import Path as P
import os,subprocess
name=P.cwd().name
out=P(os.environ['CARGO_TARGET_DIR'])/('port-'+name)
binding=out/'libprofile_k.rlib'
subprocess.run(['rustc','--edition=2021','--crate-name','profile_k','--crate-type=rlib',out/'abi'/(name+'.rs'),'-L','native='+str(out),'-l','static='+name,'-o',binding],check=True)
for checked in ['yes','no']:
    for debug in ['yes','no']:
        args=['rustc','--edition=2021','-C','overflow-checks='+checked,'-C','debug-assertions='+debug,
              'oracle/overflow.rs','--extern','k='+str(binding),'-o',out/'profile']
        if checked=='yes':args+=['--cfg','port_checked']
        subprocess.run(args,check=True)
        subprocess.run([out/'profile'],check=True)
        print('overflow='+checked+' debug='+debug)
