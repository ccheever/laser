"""One three-arm invocation per independent suite, restartable by content."""
from index import s
import hashlib, json, os, re, subprocess, sys
from pathlib import Path

suites = ["replay", "packets", "traces", "expanded", "lexemes", "oversize", "pages", "counted", "limit", "retained"]

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def verify(name):
    log = (s / (name+".log")).read_text()
    m = re.search(r': (\d+)/(\d+) passed \(Native -O3 == ASan/UBSan == Pilot\)', log)
    assert m and int(m[1]) and m[1] == m[2] and "FAIL" not in log, log[:500]
    return int(m[1])

def stamp(name):
    return [os.environ["CA_PIN"], digest(s/(name+".lsrk")), digest(s/(name+".log"))]

if __name__ == "__main__":
    for name in suites:
        path = s/(name+".lsrk")
        done = s/(name+".ok")
        log = s/(name+".log")
        if "--resume" in sys.argv and done.exists() and log.exists() and json.loads(done.read_text()) == stamp(name):
            print(name, verify(name), "previously passed on identical K input and pin",flush=True)
            continue
        print("Testing",name,flush=True)
        with log.open('w') as f:
            p = subprocess.run([os.environ["LASER"],"test",path,"--target=native64","--pilot-fuel","200000000"],stdout=f,stderr=subprocess.STDOUT)
        print(log.read_text()[:1000],flush=True)
        p.check_returncode()
        verify(name)
        done.write_text(json.dumps(stamp(name)))

def mutation_stamp():
    files=[Path('oracle/mutate.py'),Path('oracle/ordered_seeds.py'),
           s/'collection.lsrk',s/'packet-base.lsrk',s/'vectors',
           s/'work.log',s/'mutations.log',s/'linear.log',s/'unsplit.log']
    files.extend(s/f'mutation{i}.log' for i in range(26))
    return [os.environ["CA_PIN"], *map(digest,files)]

def mutation_runs():
    done=s/'seeds.ok'
    if "--resume" in sys.argv and done.exists():
        try:
            if json.loads(done.read_text())==mutation_stamp():
                print("Reusing mutation logs for identical inputs, scripts and compiler pin")
                return
        except FileNotFoundError:
            pass
    for script,log in [('mutate','mutations'),('ordered_seeds','work')]:
        with (s/(log+'.log')).open('w') as f:
            p=subprocess.run([sys.executable,'oracle/'+script+'.py'],stdout=f,stderr=subprocess.STDOUT)
        print((s/(log+'.log')).read_text()[-1000:],flush=True)
        p.check_returncode()
    done.write_text(json.dumps(mutation_stamp()))
