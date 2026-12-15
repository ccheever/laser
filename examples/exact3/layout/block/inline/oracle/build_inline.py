from run import *
from sizing_check import sources
def source():
    return join(sources+["vendor/layout/api/core/budget.lsrk","geometry/intrinsics.lsrk"]+["inline/"+f for f in Path("inline/SOURCES").read_text().splitlines()])
