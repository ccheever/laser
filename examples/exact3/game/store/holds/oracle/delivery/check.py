"""Run the original last-receipt implementation on a single thread."""
import csv
import json
import os
from pathlib import Path
import re


def check(rust,work,driver,package,test,record):
    driver.phase='delivery'
    here=Path('holds/oracle/delivery')
    out=package(rust,work/'oracle')
    os.environ['CARGO_TARGET_DIR']=str(work/'target')
    source=(rust/'game/data/src/refusal.rs').read_text()
    module=source[source.index('mod last {'):source.index('pub use last::raised;')]
    module=module[:module.rindex('}')+1]
    store=(rust/'game/store/src/refusal.rs').read_text()
    table=store[store.index('macro_rules! refusals'):store.index('/// What took a refused hold')]
    tags=re.findall(r'^    \w+\(read_id:.*?= "(E[0-9]+)":',table,re.M)
    (out/'stock.rs').write_text(module+'\n'+table+'\nconst CODES: &[&str] = &'+json.dumps(tags)+';\n')
    fallback=(rust/'game/store/tests/fallback.rs').read_text()
    body=fallback.split('fn seeded_the_replaced_sentences_are_refused() {')[1].split('\n}')[0]
    declarations=re.findall(r'    let (?:filter|without|pages|whole) = .*?;\n',body,re.S)
    assert len(declarations)==4
    start=fallback.index('fn names_both(')
    with (out/'stock.rs').open('a') as f:
        f.write(fallback[start:fallback.index('\n}',start)+2])
        f.write("\nfn stale_inputs() -> (&'static str,[&'static str;2],&'static str,[&'static str;1]) {\n")
        f.writelines(declarations)
        f.write('    (filter,without,pages,whole)\n}\n')
    (out/'main.rs').write_bytes((here/'observe.rs').read_bytes())
    raw=driver.run('cargo','run','--quiet','--locked','--offline','--bin','main',cwd=out)
    if record:
        (here/'vectors.csv').write_text(raw)
    assert raw==(here/'vectors.csv').read_text()
    from dependencies import VENDOR,verify_snapshots
    snapshots=verify_snapshots()
    code=driver.join([*VENDOR,'types.lsrk','holds/refusal.lsrk',here/'replay.lsrk'])
    bodies=[]
    for i,row in enumerate(csv.reader(raw.splitlines())):
        if row[0]=='advice':
            _,door,old,new=row
            def literal(value):
                return ''.join('\\x%02x'%b for b in bytes.fromhex(value))
            bodies.append(f'@export_abi\npub fn test_gs_obsolete_{i}() -> bool:\n'
                          f'\treturn gs_replay_replaced(door: {door}, old: b"{literal(old)}", expected: b"{literal(new)}")\n')
            continue
        door,reading,size,n,answer=row
        data=''.join('\\x%02x'%b for b in bytes.fromhex(answer))
        flag='true' if int(reading) else 'false'
        bodies.append(f'@export_abi\npub fn test_gs_delivery_{i}() -> bool:\n'
                      f'\treturn gs_deliver(door: {door}, reading: {flag}, size: {size}, expected: {n}, answer: b"{data}")\n')
    unit=work/'delivery.lsrk'
    unit.write_text(code+'\n'+'\n'.join(bodies))
    arms=test(unit,len(bodies))
    proof={t:driver.verify(unit,t) for t in ('native64','wasm32')}
    wasm=work/'delivery.wasm'
    driver.run(driver.laser,'build',unit,'--target=wasm32','--release','--lean','-o',wasm)
    count=int(driver.run('node','oracle/wasm.js',wasm))
    assert count==len(bodies)
    report=dict(driver.report,command='./check.sh delivery',rustc=driver.run('rustc','--version').strip(),
                source_sha256=driver.digest(unit.read_text()),base_snapshots=snapshots,proof=proof,
                wasm_tests=count,arms=arms,tests=len(bodies),commands=driver.steps)
    (here/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print('Rust last slot, three arms and Wasm',count,proof)
