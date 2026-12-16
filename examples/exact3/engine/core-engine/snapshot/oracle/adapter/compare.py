"""Compare actual adapter returns against the separately linked stock crate."""
import json
import re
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
        'let at = handle.checked_sub(1)? as usize;': 'if crate::fault("replace-visit") { return None; }',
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
    cap = 'snapshot_abi::builder::ce_snapshot_list_cap(items.len() as u32).unwrap() as usize'
    assert text.count(cap)==1
    text = text.replace(cap, 'if crate::fault("skip-cap") { items.len() } else { '+cap+' }')
    builder.write_text(text.replace(marker, """
        let result = if crate::fault("skip-binding") {
            Err("binding did not run".into())
        } else {
            let value = self.eval.eval_in(self.plan,b.expr,Some((&self.sites,frames)));
            if crate::fault("replace-binding") { Ok(Value::Unit) } else { value }
        };"""))
    # Copy the actual generated bindings and observe successful K returns.
    # Read the required boundary per method from the comparison calls.
    probes = dict(re.findall(r'compare_k!\(\s*(\w+),\s*(\w+),', (src/'compare_eval.rs').read_text()))
    assert probes
    remaining = set(probes.values())
    modules = []
    for part in parts:
        text = (abi/('snapshot_'+part+'.rs')).read_text()
        for entry in sorted(remaining):
            pattern = (r'(?m)^( *)pub fn (?:r#)?'+entry+r'\(.*\{\n'
                       r'(?:\1    .*\n)*?\1    (?:LaserError::from_status|status)\(.*\)\?;\n')
            text, n = re.subn(pattern, lambda m: m[0]+f'    crate::observed("{entry}");\n', text)
            if n:
                assert n == 1
                remaining.remove(entry)
        (src/('abi_'+part+'.rs')).write_text(text)
        modules.append(f'pub mod {part} {{ include!("abi_{part}.rs"); }}\n')
    assert not remaining, remaining
    (src/'bindings.rs').write_text(''.join(modules))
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
    for fault in ('skip-eval','replace-lookup','skip-run','skip-binding','replace-binding','replace-visit','skip-cap'):
        result = subprocess.run([binary,fault], cwd=cwd, capture_output=True, text=True)
        assert result.returncode and 'stock mismatch at' in result.stderr, (fault,result.stderr)
        refused.append(fault)
    bypassed = []
    for method in sorted(probes):
        result = subprocess.run([binary,'stock-'+method], cwd=cwd, capture_output=True, text=True)
        assert result.returncode and 'K bypass at '+method in result.stderr, (method,result.stderr)
        bypassed.append(method)
    report = dict(comparisons=count, refused=refused, stock_bypasses_refused=bypassed,
                  command='rustc --edition=2021 compare_eval.rs with stock artifacts and generated bindings')
    print('Evaluation ABI', report, flush=True)
    return report
