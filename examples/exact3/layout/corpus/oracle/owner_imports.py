"""Try each real record publisher separately as an owner dependency."""
import hashlib
import json
import os
from pathlib import Path

from check import COMMANDS, LASER, OUT, run
from records import declarations


def probe():
    work = OUT/'owner-imports'
    rows, _, owners, fields = declarations(work)
    report = dict(compiler_pin=os.environ['K_PIN'], exact3_pin=os.environ['EXACT3_PIN'],
                  compiler_sha256=hashlib.sha256(Path(LASER).read_bytes()).hexdigest(),
                  accepted={}, refused={}, sources={}, commands=COMMANDS)
    for origin in dict.fromkeys(owners.values()):
        source = Path(origin)
        report['sources'][origin] = hashlib.sha256(source.read_bytes()).hexdigest()
        names = [n for n in owners if owners[n]==origin]
        unit = [f'from "{source.name}" import '+', '.join(names),
                'owner LcSchemaProbe:', '\tcalls: u32=0', '\tfn inspect() -> u32:',
                '\t\tfacets no_gc', '\t\tcalls+=1']
        count = 0
        for name in names:
            params = []
            for field, _ in fields[name]:
                count += 1
                params.append(f'{field}: {count}')
            unit.append(f'\t\tlet v{count}={name}('+', '.join(params)+')')
            for i, (field, _) in enumerate(fields[name], count-len(params)+1):
                unit.append(f'\t\tif v{count}.{field}!={i}: return {i}')
        unit.append('\t\treturn calls+1000')
        p = work/'owned.lsrk'
        p.write_text('\n'.join(unit)+'\n')
        code, output = run(LASER,'build',p,'--release','--lean','--owner','LcSchemaProbe',
                           '--static-lib',work/'libowned.a','--emit-abi',work,'--json',failure=None)
        if code:
            reason = 'owner dependencies must contain only public records and imports'
            assert code==1 and reason in output.decode() and source.name!='shared.lsrk',output
            report['refused'][origin] = dict(records=names, fields=count, reason=reason)
            continue
        program = work/'exercise.rs'
        program.write_text("""#[allow(dead_code)]
mod bindings { include!("owned.rs"); }
fn main() {
    let mut state = bindings::host::Session::new(2).unwrap();
    state.create(0).unwrap();
    state.create(1).unwrap();
    assert_eq!(state.inspect(0), Ok(1001));
    assert_eq!(state.inspect(1), Ok(1001));
    assert_eq!(state.inspect(0), Ok(1002));
}
""")
        run('rustc','--edition=2021',program,f'-Lnative={work}','-lstatic=owned','-o',work/'exercise')
        run(work/'exercise')
        report['accepted'][origin] = dict(records=names, fields=count, calls=3,
                                          instances=2, lean=json.loads(output)['lean_ir'])
    print('Direct owner imports:',sum(len(v['records']) for v in report['accepted'].values()),
          'of',len(rows),'records',flush=True)
    Path('shared/owner-imports.json').write_text(json.dumps(report,indent=2)+'\n')


if __name__=='__main__':
    probe()
