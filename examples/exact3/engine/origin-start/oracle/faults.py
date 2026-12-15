"""Keep semantic faults in addition to the operator sample from kmutate."""
import re
import subprocess

FAULTS = [
    ('first key byte', 'for i in 0..<key.len:', 'for i in 1..<key.len:'),
    ('one answer waited', 'if s[0]!=0: s[12]=1', 'if s[0]>1: s[12]=1'),
    ('partition at stage 25', 'ost_install(partition:, source:)', 'ost_install(partition: false, source:)'),
    ('non-store links', 'kind==7 and family==2 and code==305', 'family==2 and code==305'),
    ('non-store denial', 'kind==7 and family==1 and code==SAPI_DENIED', 'family==1 and code==SAPI_DENIED'),
    ('size above u32', 'return needed<=as_u64(available)', 'return needed>4294967295 or needed<=as_u64(available)'),
    ('redacted detail requested', 'if plan[i]==field: return true', 'if field==2 or plan[i]==field: return true'),
    ('message padding', 'var n: u64=0\n\tfor i in 0..<plan.len:', 'var n: u64=1\n\tfor i in 0..<plan.len:'),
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
