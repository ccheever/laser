import shutil
from group_runner import rustc,run,oracle,work,evidence
from tree import literal

def payload(replay,vectors):
    for p in (oracle/'payload.rs',oracle/'adapter/value.rs'):
        shutil.copyfile(p,work/p.name)
    rustc('payload','charge','-L','native=.','-l','static=payload',deps=('serde_json',))
    data=run(2,'charges',['./charge'])
    vectors('payload/charges',data)
    program='from "payload.lsrk" import cli_payload_bytes\n'
    for i,line in enumerate(data.splitlines()):
        *args,expected=line.split('\t')
        args=[literal(bytes.fromhex(x)) for x in args]
        program+=f'pub fn test_cli_charge_{i}() -> bool:\n\treturn cli_payload_bytes(kind: {args[0]}, generation: {args[1]}, shape: {args[2]}, state: {args[3]})=={expected}\n'
    invalid=[b'',b'\x01\x02',b'\x09',b'\x03',b'\x03\1\0\0\0',b'\x03\1\0\0\0\xff',b'\x04\1\0\0\0',b'\x06'+bytes(7),
             b'\x07'+bytes(15),b'\x06'+bytes.fromhex('000000000000f07f'),b'\x06'+bytes.fromhex('010000000000f07f')]
    for i,tape in enumerate(invalid):
        program+=f'pub fn test_cli_bad_charge_{i}() -> bool:\n\treturn cli_payload_bytes(kind: b"", generation: b"", shape: b"", state: {literal(tape)})==-2\n'
    for i in range(3):
        args=[literal(b'\xff' if i==j else b'') for j in range(3)]
        program+=f'pub fn test_cli_bad_header_{i}() -> bool:\n\treturn cli_payload_bytes(kind: {args[0]}, generation: {args[1]}, shape: {args[2]}, state: b"\\x00")==-2\n'
    replay('payload',program)
    n=int(run(2,'generated_payloads',['./charge','sweep']))
    assert n>=1000000
    evidence['rungs']['2'][-1].update(seed=956,cases=n)
