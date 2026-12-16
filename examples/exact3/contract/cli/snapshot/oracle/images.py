import shutil
from group_runner import rustc,run,oracle,rust,work,evidence
from tree import literal

def images(replay,vectors):
    src=(rust/'contract/cli/src/snapshot.rs').read_text()
    (work/'local_image.rs').write_text(src[src.index('pub(crate) fn local_image('):src.index('fn referenced_styles(')])
    shutil.copyfile(oracle/'adapter/image.rs',work/'image_adapter.rs')
    shutil.copyfile(oracle/'images.rs',work/'images.rs')
    rustc('images','image_paths','-L','native=.','-l','static=images',deps=('contract_syntax',))
    data=run(2,'image_paths',['./image_paths'])
    vectors('images/paths',data)
    program='from "images.lsrk" import cli_snapshot_local_image\n'
    cases=[(bytes.fromhex(encoded),want) for encoded,want in (s.split('\t') for s in data.splitlines())]
    good=bytes([1,1,0,0,0,65])
    template=bytes([3,1,0,0,0,4,2,0,0,0,65,47])
    for raw in [good,template]:
        cases.extend((raw[:i],'false') for i in range(len(raw)))
        cases.append((raw+good,'false'))
        cases.append((raw,'true'))
    for bad in [b'\2'+good,b'\1\1\0\0\0\xff',bytes([3,1,0,0,0,1])+good[1:],bytes([2]),bytes([3,2,0,0,0])+template[5:]]:
        cases.append((bad,'false'))
    for i in range(0,len(cases),8):
        program+=f'pub fn test_cli_paths_{i}() -> bool:\n'
        for raw,want in cases[i:i+8]:
            program+=f'\tif cli_snapshot_local_image({literal(raw)})!={want}: return false\n'
        program+='\treturn true\n'
    replay('images',program)
    n=int(run(2,'generated_images',['./image_paths','sweep']))
    assert n>=1000000
    evidence['rungs']['2'][-1].update(seed=1289,cases=n)
