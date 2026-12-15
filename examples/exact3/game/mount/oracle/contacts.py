"""Build the optional contact configuration against Cargo's exact artifacts."""
from pathlib import Path
import os,subprocess as sp
def dependencies(flags):
    result=[]
    i=0
    while i<len(flags):
        if flags[i]=="--extern" and flags[i+1].startswith("exact_game_mount="):
            i+=2
        else:
            result.append(flags[i])
            i+=1
    return result

def contact(game,libdir,tmp,flags,which):
    dst=tmp/("contacts-"+which)
    dst.mkdir()
    args=["rustc","--edition=2021","--cfg","exact_game_two_contacts","-Lnative="+str(libdir)]
    rlib=dst/"libexact_game_mount.rlib"
    base=dependencies(flags)
    sp.run([*args,"--crate-name","exact_game_mount","--crate-type=rlib",game/"mount/src/lib.rs","-o",rlib,*base],check=True)
    sp.run([*args,"--test",game/"mount/tests/drive.rs","-o",dst/"drive",*base,"--extern","exact_game_mount="+str(rlib),"-lstatic=mount"],check=True)
    p=sp.run([dst/"drive","--test-threads=1"],stdout=sp.PIPE,text=True)
    (dst/'log').write_text(p.stdout)
    p.check_returncode()
    return p.stdout
