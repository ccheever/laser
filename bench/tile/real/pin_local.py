"""Keep pin_environment.py's inventory, recording unavailable tools explicitly."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
from protocol import HERE, ROOT, STAGE, TILE


def main():
    commands={}
    def command(argv):
        result=subprocess.run(argv,text=True,capture_output=True,cwd=ROOT)
        commands[' '.join(map(str,argv))]=dict(status=result.returncode,stdout=result.stdout,stderr=result.stderr)
        return result.stdout.strip()
    sdk=Path(command(['xcrun','--sdk','macosx','--show-sdk-path']))
    command(['system_profiler','-json','SPHardwareDataType','SPDisplaysDataType'])
    # Do not retain hardware serials/UUIDs in the checked-in inventory.
    hardware_key='system_profiler -json SPHardwareDataType SPDisplaysDataType'
    hardware=json.loads(commands[hardware_key]['stdout'])
    allowed={'_name','chip_type','machine_model','machine_name','number_processors','physical_memory',
             'sppci_model','sppci_cores','spdisplays_mtlgpufamilysupport'}
    commands[hardware_key]['stdout']=json.dumps({k:[{a:b for a,b in row.items() if a in allowed} for row in v]
                                               for k,v in hardware.items()})
    for argv in (['sw_vers'],['xcrun','metal','-print-resource-dir'],['xcrun','metal','--version'],
                 ['xcrun','clang++','--version'],['rustc','--version'],['node','--version'],['uptime'],
                 [str(TILE/'.venv/bin/python'),'-m','pip','freeze'],
                 ['git','-C',str(STAGE/'llama.cpp'),'rev-parse','HEAD'],
                 ['git','-C',str(STAGE/'llama.cpp'),'status','--porcelain']):
        command(argv)
    headers=[]
    for framework,names in [('MetalPerformancePrimitives',['MetalPerformancePrimitives.h','MPPTensorOpsMatMul2d.h']),
                            ('Metal',['MTLDevice.h','MTLLibrary.h','MTLComputePipeline.h','MTLCommandBuffer.h'])]:
        headers += [sdk/'System/Library/Frameworks'/(framework+'.framework')/'Headers'/name for name in names]
    files=[p for p in (ROOT/'crates/laser-tile').rglob('*') if p.is_file()]
    files += [p for p in (ROOT/'bench/tile').iterdir() if p.suffix in ('.py','.mm','.h','.metal','.inc')]
    files += [p for p in (STAGE/'target/release/examples').glob('*') if p.is_file() and p.stat().st_mode&0o111]
    files += [p for p in (STAGE/'target/laser-tile').glob('layer-driver-*') if p.is_file()]
    files += [p for p in (TILE/'.build').glob('*') if p.is_file() and p.stat().st_mode&0o111]
    result=dict(utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),commands=commands,
                hashes={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files+headers if p.exists()},
                unavailable_headers=[str(p) for p in headers if not p.exists()])
    (HERE/'results/environment-local.json').write_text(json.dumps(result,indent=2)+'\n')


if __name__=='__main__':main()
