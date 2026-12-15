"""Use the web lead's assembler and verify the design dependencies and the lead’s embed interface."""
from stage import root,work
import json,os,sys

def joined():
    saved=os.getcwd()
    sys.path.insert(0,str(root.parent/'oracle'))
    try:
        os.chdir(root.parent)
        from join import build
        groups=['embed','edits','publication','design']
        log={}
        build(groups,work,log)
        info=dict(groups=groups,command='./check.sh joined',
                  exports=log['public_functions'],embed=log['embed'],native64=log['native64'],
                  wasm32=log['wasm32'],sha256=log['sha256'])
        (work/'joined.json').write_text(json.dumps(info,indent=2)+'\n')
        print(info,flush=True)
    finally:
        os.chdir(saved)
        sys.path.pop(0)

if __name__=='__main__': joined()
