"""Compare actual adapter returns against the separately linked stock crate."""
import json
from pathlib import Path
import shutil
import subprocess


def exercise(rust, work, tree, abi, parts):
    src = work / 'eval-oracle'
    folder = src / 'adapted'
    folder.mkdir(parents=True, exist_ok=True)
    for path in (tree/'engine/core-engine/src/style_snapshot').glob('*.rs'):
        shutil.copy(path, folder / path.name)
    shutil.copy(rust/'engine/core-engine/src/style_snapshot/mod.rs', src/'stock_mod.rs')
    shutil.copy('oracle/compare_eval.rs', src/'compare_eval.rs')
    module = folder/'mod.rs'
    code = module.read_text().replace('mod harness;', '').replace('use super::*;', 'use exact_engine_api::Node;')
    # The public static constructors need no CoreEngine instance.
    code = code[:code.index('impl<const DATA: bool')] + code[code.index('/// Project a static'):]
    # Faults are injected only in this scratch copy. Compare the stock
    # return even if the mutated path itself completes successfully.
    changes = {
        'let action = handle(k.borrow_mut().evaluate': 'if crate::fault("skip-eval") { return Ok(Value::Unit); }',
        'let pk = pk.unwrap();': 'if crate::fault("replace-lookup") { return Ok(Value::NONE); }',
    }
    for marker, before in changes.items():
        assert code.count(marker) == 1
        code = code.replace(marker, before + '\n' + marker)
    marker = '6 => match run(&programs'
    assert code.count(marker) == 1
    code = code.replace(marker, '6 if crate::fault("skip-run") => lend(&mut values, Value::Unit)?,\n' + marker)
    module.write_text(code)
    builder = folder/'builder.rs'
    text = builder.read_text()
    marker = 'let result=self.eval.eval_in(self.plan, b.expr, Some((&self.sites,frames)));'
    assert text.count(marker) == 1
    builder.write_text(text.replace(marker, """
        let result = if crate::fault("skip-binding") {
            Err("binding did not run".into())
        } else {
            let value = self.eval.eval_in(self.plan,b.expr,Some((&self.sites,frames)));
            if crate::fault("replace-binding") { Ok(Value::Unit) } else { value }
        };"""))
    (src/'bindings.rs').write_text(''.join(
        f'pub mod {part} {{ include!({json.dumps(str(abi / ("snapshot_"+part+".rs")))}); }}\n'
        for part in parts))
    cmd = ['cargo','test','--offline','--locked','-p','exact-core-engine','--features','development',
           '--lib','--no-run','--message-format=json']
    data = subprocess.check_output(cmd, cwd=rust, text=True)
    dirs = {Path(p).parent for record in map(json.loads,data.splitlines()) for p in record.get('filenames',[])}
    libs = {record['target']['name']:p for record in map(json.loads, data.splitlines())
            for p in record.get('filenames',[]) if p.endswith('.rlib')}
    wanted = ('exact_core_engine','contract','exact_plan','exact_core_eval','exact_plan_analysis',
              'exact_core','exact_engine_api','exact_kernel_style','exact_core_route',
              'exact_plan_kernel_helpers','exact_core_plan','exact_route')
    binary = src/'eval_compare'
    subprocess.run(['rustc','--edition=2021',src/'compare_eval.rs','-o',binary,
                    *[arg for d in sorted(dirs) for arg in ('-L',d)],
                    *[arg for name in wanted for arg in ('--extern',name+'='+libs[name])],
                    '-L',abi,*['-lstatic=snapshot_'+part for part in parts]],check=True)
    cwd = rust/'engine/core-engine'
    count = int(subprocess.check_output([binary], cwd=cwd, text=True))
    assert count > 0
    refused = []
    for fault in ('skip-eval','replace-lookup','skip-run','skip-binding','replace-binding'):
        result = subprocess.run([binary,fault], cwd=cwd, capture_output=True, text=True)
        assert result.returncode and 'stock mismatch at' in result.stderr, (fault,result.stderr)
        refused.append(fault)
    report = dict(comparisons=count, refused=refused,
                  command='rustc --edition=2021 compare_eval.rs with stock artifacts and generated bindings')
    print('Evaluation ABI', report, flush=True)
    return report
