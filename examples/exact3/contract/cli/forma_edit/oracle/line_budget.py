"""Exercise exactly the trial's failure branch with a one-byte line arena."""
from pathlib import Path
def limited(text):
    allocation='Arena[CliParamLine]=arena_new(0)'
    assert text.count(allocation)==1
    return text.replace('@export_abi\n','').replace('pub fn cli_fe_add_line(', 'fn cli_fe_limited_add(').replace(allocation,'Arena[CliParamLine]=arena_new(1)')
if __name__=='__main__':
    print(limited(Path('line_loan.lsrk').read_text()))
