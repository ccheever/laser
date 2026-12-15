from pathlib import Path
import re
def select(file,*names):
    s=Path(file).read_text()
    return ''.join(re.search('^(?:pub )?(?:fn|record) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',s,re.M)[0]+'\n\n' for name in names)
def dependencies():
    return select('vendor/num/lib.lsrk','num_is_css_number','num_roundtrip_basis_points')+select('vendor/core/literal.lsrk','core_basis_points')
if __name__=='__main__':print(dependencies(),end='')
