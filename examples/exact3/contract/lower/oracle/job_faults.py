"""Call a job's boundary exports with a short explicit output limit."""
import os
from pathlib import Path
import shutil
import subprocess
import sys


def check_limits(name, count):
    oracle=Path(__file__).resolve().parent
    shutil.copyfile(oracle/(name+'_faults.lsrk'),'faults.lsrk')
    subprocess.run([os.environ['LASER'],'build','faults.lsrk','--target=wasm32','--release','--lean',
                    '--wasm-export',f'laser_cl_{name}_guard',
                    '--wasm-export',f'laser_cl_{name}_capacity'],check=True)
    subprocess.run(['node',oracle/'service_faults.js',name,str(count)],check=True)


if __name__=='__main__':
    check_limits(sys.argv[1],int(sys.argv[2]))
