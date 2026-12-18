"""Post-freeze replay. Keep new evidence out of the original timing arms."""
from pathlib import Path
import json
import os
import random
import shutil
import sys
from build import HERE, run, replay, identity
from prove import prove


def columns(root):
    rng = random.Random(134)
    def values(n):
        return [rng.getrandbits(32) for _ in range(n)]
    with (root/"columns").open("w") as cases:
        for n in (0,1,2,3,4,7,8,9,37,256,1921):
            for fill in (False,True):
                s,add,remove = values(4*n),values(4*n),values(4*n)
                if fill:
                    s,add,remove = [0,2**32-1,0,1]*n,[1,1,0,0]*n,[2,0,1,1]*n
                expected = [(x+y-z)%2**32 for x,y,z in zip(s,add,remove)]
                print(*(str(q).replace(" ","") for q in (s,add,remove,"=>",1,expected)),file=cases)
        print("[1] [2] [3] => 0 [1]",file=cases)
        print("[1,2,3,4] [] [5,6,7,8] => 0 [1,2,3,4]",file=cases)


def slide(root):
    columns(root)
    log = run(root,os.environ["LASER"],"test-region",HERE/"slide.lsrk",HERE/"slide.lsrm",
              "--replay","columns","--exact-body","--caller","slide","--json")
    (root/"slide.json").write_text(log)
    j = json.loads(log)
    assert j["passed"] and j["test_only"] and not j["selectable"] and not j["proved"]
    assert j["direct_site_checked"] and j["region_calls"]==22
    assert j["cases"]==j["expected_cases"]==24 and j["direct_linked_words"]==12
    print("slide",j["cases"],j["region_calls"],j["direct_leaf_blake3"])


if __name__=="__main__":
    assert __debug__
    root = Path(sys.argv[1]).resolve()
    root.mkdir()
    identity(root)
    shutil.copytree(HERE/"jade",root/"jade")
    slide(root)
    for name in ("scan.lsrm","short.lsrm","tree.lsrm"):
        replay(root,name)
    prove(root/"jade")
