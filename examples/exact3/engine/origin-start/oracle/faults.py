"""Keep semantic faults in addition to the operator sample from kmutate."""
import re
import subprocess

FAULTS = [
    ('directory', 'b"Accounts/"', 'b"AccountS/"'),
    ('key', 'key_bytes!=64', 'key_bytes!=63'),
    ('retry', 'cause<=6', 'cause<6'),
    ('redaction', 'code==SAPI_DENIED:', 'code==SAPI_NOT_STORE:'),
    ('link text', 'family==2 and code==305', 'family==3 and code==305'),
    ('partition', 'if partition: return 5', 'if partition: return 6'),
    ('selection', 'if projected!=writer', 'if projected==writer'),
    ('paging', 'if pages and not account', 'if pages and account'),
    ('writer drop', 'if event==3: return 0', 'if event==3: return 1'),
    ('timeout', 'nanos>=fraction', 'nanos>fraction'),
    ('new clock', 'return 26\n\tif stage==26', 'return 27\n\tif stage==26'),
    ('opening', 'if result==304: return 8', 'if result==304: return 17'),
    ('post', 'x: outstanding, y: 1', 'x: outstanding, y: 0'),
    ('give back', 'if a==5: return 19', 'if a==5: return 18'),
    ('delivery', 'x: count, y: 1', 'x: count, y: 2'),
    ('untaken', 'verdict==EA_CANCELLED', 'verdict==EA_ACCEPTED'),
    ('close debts', 's[7]=a', 's[7]=b'),
    ('close receipt', 's[10]=1', 's[10]=0'),
    ('end count', 'let refused=s[14]', 'let refused=s[15]'),
    ('notification', 'return delivered', 'return not delivered'),
]

def exercise(L,S,n):
    original=(S/"replay.lsrk").read_text()
    victims={}
    for name,old,new in FAULTS:
        assert old in original,name
        (S/"fault.lsrk").write_text(original.replace(old,new,1))
        subprocess.run([L,"build",S/"fault.lsrk","--release","--target=wasm32","--lean",
                        "-o",S/"fault.wasm"],stdout=subprocess.DEVNULL,check=True)
        run=subprocess.run(["node","oracle/wasm.js",S/"fault.wasm",str(n)],capture_output=True,text=True)
        test=re.search(r"Error: laser_(test_ost_\w+)",run.stderr)
        assert run.returncode and test,(name,run.stderr)
        victims[name]=test[1]
    return victims
