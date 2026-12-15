from stock import reset,overlay,crate,base
from adapter.install import install
import subprocess,re,os
def integrate(commands):
    reset()
    install(crate,base)
    results={}
    for package in ['exact-partition-writer','exact-origin-start']:
        cmd=f'cargo test --locked --offline -p {package} -- --test-threads=2'
        commands.append(cmd)
        log=base/f'{package}.log'
        with log.open('w') as stream:
            status=subprocess.call(cmd.split(),cwd=overlay,stdout=stream,stderr=subprocess.STDOUT)
        output=log.read_text()
        if status:
            print(output[-4000:])
            raise RuntimeError(log)
        passed=sum(map(int,re.findall('test result: ok. (\\d+) passed',output)))
        assert passed
        results[package]=passed
        print(package,passed)
    return results

if __name__=='__main__':integrate([])
