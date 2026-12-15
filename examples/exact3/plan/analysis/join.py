"""Assemble the production or replay module without a Rust checkout."""
import re
from pathlib import Path

src = Path(__file__).resolve().parent


def assemble(parts):
    chunks = []
    for part in parts.split():
        code = (src / (part + '.lsrk')).read_text()
        if part == 'vendor/data/seam/request':
            code = next(line for line in code.splitlines()
                        if line.startswith('const SEAM_MAX_HOST_WORK_BYTES:'))
        chunks.append(code)
    lines = '\n'.join(chunks).splitlines()
    body = '\n'.join(line for line in lines if not line.startswith('from ')) + '\n'
    return body


def validate(body):
    # Guard against silent resolution to zero and accidentally shadowed ROM.
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum) (\w+)', body, re.M)
    refs = set(re.findall(r'\b((?:pa|plan|base|num)_\w+)\(', body))
    if len(set(names)) != len(names):
        raise ValueError([name for name in set(names) if names.count(name) > 1])
    if refs - set(names):
        raise ValueError(sorted(refs - set(names)))
    return body


modules={'page':'vendor/plan/types vendor/plan/scalar vendor/plan/page common page'}
modules['reads']='vendor/plan/types vendor/base/text vendor/plan/reader layout vendor/plan/decode vendor/base/fields vendor/base/number types common format plan code viewport viewport_reads'
modules['project']='vendor/plan/types vendor/base/text vendor/base/fields vendor/base/number vendor/num/records vendor/num/decimal vendor/num/writer vendor/num/digits vendor/num/text common format viewport media'
modules['surface']='vendor/plan/types vendor/base/text vendor/plan/reader vendor/base/fields vendor/base/number vendor/num/records vendor/num/decimal types common format plan lib canvas_performance surface_record strings reader decode'
modules['check']='vendor/plan/types vendor/base/text vendor/base/fields vendor/base/number vendor/base/radix vendor/base/pull vendor/base/json common format tools'
modules['values']='vendor/plan/types vendor/base/text vendor/plan/reader vendor/base/fields vendor/base/number common format plan lib canvas_performance surface_record values'
modules['scans']='vendor/plan/types vendor/base/text vendor/plan/reader layout vendor/plan/decode common plan code rows row_deps scans'
modules['delivery']='vendor/base/text vendor/base/fields vendor/base/number vendor/base/radix vendor/base/pull vendor/base/json vendor/plan/types types common space strings oracle/linked delivery'
modules['device']='vendor/plan/types types common space device_table device'
modules['viewport']='vendor/plan/types vendor/base/fields vendor/base/number common format viewport'
def join(parts):
    if 'surface_record' in parts.split() and 'vendor/data/seam/request' not in parts.split(): parts='vendor/data/seam/request '+parts
    return validate(assemble(parts))

if __name__ == '__main__':
    print(validate(join((src / 'order').read_text())), end='')
