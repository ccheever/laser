from run import *
def api(file,name):
    text=Path("vendor/layout/api",file+".lsrk").read_text()
    start=text.index("fn "+name+"(")
    return text[start:text.index("\n\n",start)]+"\n"

def source():
    return join(["vendor/layout/api/shared.lsrk",*units,"vendor/layout/api/core/types.lsrk","vendor/layout/api/core/ratio.lsrk","vendor/layout/api/views/scroll.lsrk","vendor/layout/api/core/lib.lsrk","vendor/layout/api/core/budget.lsrk","vendor/layout/api/text/lines.lsrk","shared.lsrk","shared/alignment.lsrk","geometry/logical.lsrk","geometry/geometry.lsrk","alignment/alignment.lsrk"]+["reuse/"+f for f in Path("reuse/SOURCES").read_text().splitlines()]+["frame/"+f for f in Path("frame/SOURCES").read_text().splitlines()])+api("core/host","la_leaf_metrics_fixed")+api("core/host","la_host_length")+api("tree/admission","la_tree_keyword_refusal")
