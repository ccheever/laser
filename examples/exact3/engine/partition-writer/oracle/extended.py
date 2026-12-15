"""Run the optional writer tests on a second copy, sharing no live fixtures."""
import fcntl, hashlib, json, os, re, shutil, subprocess
from stock import P,base,tree
from adapter.install import install

cmd='cargo test --locked --offline --release -p exact-partition-writer --lib -- --ignored --test-threads=2'

def key():
    h=hashlib.sha256()
    for path in [base/'libpw.a',base/'abi/writer.rs',*sorted(P('oracle/adapter').rglob('*'))]:
        if path.is_file():h.update(path.read_bytes())
    # A new stock capture is a new run, even when every input is unchanged.
    return [os.environ['EXACT3_PIN'],os.environ['K_PIN'],h.hexdigest(),(base/'capture').stat().st_ino,cmd]

def sweep():
    overlay=base/'reference'
    rel=P('engine/partition-writer')
    if not overlay.exists():
        shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    shutil.copytree(tree/rel,overlay/rel,dirs_exist_ok=True)
    install(overlay/rel,base)
    for f in (tree/rel).rglob('*.rs'):
        if f.name.endswith('tests.rs') or f.parent.name=='tests':
            assert f.read_bytes()==(overlay/f.relative_to(tree)).read_bytes()
    log=base/'extended.log'
    with log.open('w') as stream:
        status=subprocess.call(cmd.split(),cwd=overlay,stdout=stream,stderr=subprocess.STDOUT)
    output=log.read_text()
    if status:
        print(output[-4000:])
        raise RuntimeError(log)
    return int(re.findall(r'test result: ok\. (\d+) passed; 0 failed;',output)[-1])

def extended():
    # Allow a second shell to start the long sweep during the stock walk.
    # A receipt is consumed once and applies only to that same capture.
    receipt=base/'capture/extended.json'
    with (base/'sweep.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        fingerprint=key()
        if __name__=='__main__':
            count=sweep()
            assert key()==fingerprint
            receipt.write_text(json.dumps([fingerprint,count]))
            return count
        if receipt.exists():
            done,count=json.loads(receipt.read_text())
            receipt.unlink()
            assert done==fingerprint
            return count
        return sweep()

if __name__=='__main__':print(extended())
