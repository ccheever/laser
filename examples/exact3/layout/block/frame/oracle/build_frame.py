from run import *
def source():
    return join(["vendor/layout/api/shared.lsrk",*units,"vendor/layout/api/core/types.lsrk","vendor/layout/api/core/ratio.lsrk","vendor/layout/api/views/scroll.lsrk","vendor/layout/api/core/lib.lsrk","vendor/layout/api/core/budget.lsrk","vendor/layout/api/text/lines.lsrk","shared.lsrk","geometry/logical.lsrk","geometry/geometry.lsrk","alignment/alignment.lsrk"]+["reuse/"+f for f in Path("reuse/SOURCES").read_text().splitlines()]+["frame/"+f for f in Path("frame/SOURCES").read_text().splitlines()])
