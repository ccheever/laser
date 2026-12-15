"""The base package has its own export list. Use the evaluator's ABI."""
from pathlib import Path

def evaluator():
    for part in Path('modules').read_text().split():
        body=Path(part).read_text()
        if part.startswith('vendor/base/'):
            body=body.replace('@export_abi\n','')
        yield body

if __name__=='__main__':
    print('\n'.join(evaluator()))
