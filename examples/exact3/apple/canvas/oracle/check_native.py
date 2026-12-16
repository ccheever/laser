import json
from pathlib import Path

def native(run,tree,work):
    raw=run(['cargo','build','--offline','--locked','-p','exact-canvas','--message-format=json'],tree)
    paths=[Path(x) for row in map(json.loads,raw.splitlines()) for x in row.get('filenames',[]) if x.endswith(('.rlib','.rmeta'))]
    canvas=next(x for x in paths if x.name=='libexact_canvas.rlib' or (x.name.startswith('libexact_canvas-') and x.suffix=='.rlib'))
    rust=Path('oracle/native.rs').read_text().replace('../canvas/commands.rs','exact/apple/canvas/commands.rs')
    original=(tree/'apple/canvas/session.rs').read_text()
    checked=original[original.index('                for list in &drawing.lists'):original.index('            },',original.index('                for list in &drawing.lists'))]
    rust=rust.replace('// ORIGINAL BATCH CHECK',checked.replace('&drawing.lists','lists'))
    (work/'adapter.rs').write_text(Path('oracle/adapter/commands.rs').read_text())
    (work/'native.rs').write_text('#[path="abi/unit.rs"] mod k_canvas;\n'+rust)
    run(['rustc','--edition=2021','-Awarnings','-O','native.rs','--extern','exact_canvas='+str(canvas),
         *sorted({'-Ldependency='+str(x.parent) for x in paths}),'-Lnative=.','-lstatic=apple_canvas','-o','native'])
    total,multiple,batch_lists=map(int,run(['./native']).split())
    single=total-multiple-1  # one empty input
    assert single>=1000000 and multiple>=1000000 and batch_lists>=2*multiple
    print('list batches',total,'multi-list',multiple,'record lists',single+batch_lists)
    return total,multiple,single+batch_lists
