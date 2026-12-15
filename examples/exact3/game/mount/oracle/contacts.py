"""Build the optional contact configuration against Cargo's exact artifacts."""
from pathlib import Path
import os,subprocess as sp
def contact(game,libdir,tmp,flags,which):
    dst=tmp/("contacts-"+which)
    dst.mkdir()
    args=["rustc","--edition=2021","--cfg","exact_game_two_contacts","-Lnative="+str(libdir)]
    rlib=dst/"libexact_game_mount.rlib"
    base=[x for x in flags if "exact_game_mount=" not in x]
    base=[x for i,x in enumerate(base) if x!='--extern' or i+1<len(base) and '=' in base[i+1] and not base[i+1].startswith('-')]
    sp.run([*args,"--crate-name","exact_game_mount","--crate-type=rlib",game/"mount/src/lib.rs","-o",rlib,*base],check=True)
    sp.run([*args,"--test",game/"mount/tests/drive.rs","-o",dst/"drive",*base,"--extern","exact_game_mount="+str(rlib),"-lstatic=mount"],check=True)
    p=sp.run([dst/"drive","--test-threads=1"],stdout=sp.PIPE,text=True)
    (dst/'log').write_text(p.stdout)
    p.check_returncode()
    return p.stdout
