from pathlib import Path
import re
from replay import test_cases
import sections

def units():
    core=["vendor/base/text.lsrk","vendor/base/radix.lsrk","../ordering/parse.lsrk","../ordering/escape.lsrk","../ordering/format.lsrk"]
    common=core+["../catalogue_inputs/recipe.lsrk"]
    base=[x for x in Path("order").read_text().splitlines() if x.startswith(("vendor/base/","../"))]
    def text(p):
        return re.sub(r"^from .*","",Path(p).read_text(),flags=re.M)
    def join(paths):
        return "\n".join(map(text,paths))+"\n"
    def fixed(*names):return "\n".join(test_cases(names))
    def probes(needle):return "\n".join(c for c in sections.cases() if needle in c)
    private=text("oracle/private.lsrk")
    extra=private.index("// The effect")
    prelude=text("paths.lsrk").split("fn at_link_directory")[0]
    sources=text("hooks.lsrk")
    helper=sources[sources.index("fn at_link_source"):sources.index("// An empty list")]
    return {
        "entitle.lsrk":("", "\n"+fixed("entitle")),
        "paths.lsrk":(join(base),"\n"+text("sdk.lsrk")+"\n"+fixed("archive","link","source","fixtures")+private[:extra]),
        "sdk.lsrk":(join(base+["paths.lsrk"]),"\n"+fixed("fold")+private[:extra]),
        "hooks.lsrk":(join(core)+prelude+text("minimum.lsrk"),"\n"+fixed("deployment","hook","prefix","text","blur")),
        "minimum.lsrk":(join(core)+prelude,"\n"+sources+"\n"+fixed("deployment")+text("oracle/minimum.lsrk")),
        "hosts.lsrk":(join(core)+prelude+helper,"\n"+private[extra:]+"\n"+fixed("video")+text("oracle/host_refusal.lsrk")),
        "verify.lsrk":(join(core)+prelude,"\n"+probes("test_link_verify_")),
        "progress.lsrk":(join(core)+prelude+text("link.lsrk"),"\n"+text("oracle/progress.lsrk")),
        "link.lsrk":(join(core)+prelude,"\n"+probes("test_link_piece_")+"\n"+probes("test_link_flags_")+text("oracle/job.lsrk"))
    }
