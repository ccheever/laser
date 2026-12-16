"""Combine the group and suite evidence without losing either failure status."""
import json
import os
from pathlib import Path
import sys

import inputs

report = Path(__file__).resolve().parents[1]/'evidence.json'
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'contract-check'
data = json.loads(report.read_text())
inputs.record(data)
if sys.argv[1:] == ['--suites']:
    suites = json.loads((target/'render-suites.json').read_text())
    data['rungs']['3'] = suites.pop('steps')
    data['failed_steps'].extend(suites.pop('failed_steps'))
    data.update(suites)
    data['integration_target'] = '$WORK/tree/target'
    data['integration_tmpdir'] = '$CARGO_TARGET_DIR/../contract-fixtures'
    data['adapter_env'] = dict(CLI_WORK='$WORK',RUSTC_WRAPPER='$CLI/oracle/adapter/compiler.py',
                               RUSTDOCFLAGS='-L dependency=$WORK --extern cli_k=$WORK/libcli_k.rlib')
data['case_directory'] = '$WORK/cases'
if 'KPORT' in os.environ:
    pin = (Path(os.environ['KPORT'])/'compiler-pin').read_text().strip()
    if pin!=data['compiler_pin']:
        data['failed_steps'].append('compiler pin changed during replay')
report.write_text(json.dumps(data,indent=2)+'\n')
if data['failed_steps']:
    print('Failed checks',data['failed_steps'])
    sys.exit(1)
