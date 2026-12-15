"""One three-arm invocation per independent suite, restartable by content."""
from index import s
import hashlib, json, os, re, subprocess, sys
from pathlib import Path

suites = ["replay", "packets", "traces", "expanded", "lexemes", "oversize", "pages", "limit", "retained"]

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
            p = subprocess.run([os.environ["LASER"],"test",path,"--target=native64"],stdout=f,stderr=subprocess.STDOUT)
        print(log.read_text()[:1000],flush=True)
        p.check_returncode()
        verify(name)
        done.write_text(json.dumps(stamp(name)))
