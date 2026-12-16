from pathlib import Path
import re
from replay import test_cases
import sections

def standalone():
    for name in Path("order").read_text().splitlines():
        if name=="../canvas/num_rows.lsrk":
            assert Path("vendor/num/records.lsrk").read_text().split("// Append template")[0].rstrip().endswith(Path(name).read_text().split("\n",1)[1].rstrip())
            yield "vendor/num/records.lsrk"
            yield "vendor/num/decimal.lsrk"
        else:
            yield name

def units():
    core=["vendor/base/text.lsrk","vendor/base/radix.lsrk","../ordering/parse.lsrk","../ordering/escape.lsrk","../ordering/format.lsrk"]
    common=core+["../catalogue_inputs/recipe.lsrk"]
    base=[x for x in standalone() if x.startswith(("vendor/","../"))]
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
    shared=join(core)+prelude
    equal=text("link.lsrk").split("fn at_link_equal",1)[1].split("fn at_link_defines",1)[0]
    return {
        "decisions.lsrk":("", "\n"+text("oracle/decisions.lsrk")),
        "tables.lsrk":(shared,"\n"+text("oracle/tables.lsrk")),
        "arguments.lsrk":(shared+"fn at_link_equal"+equal,"\n"+text("oracle/arguments.lsrk")),
        "entitle.lsrk":("", "\n"+fixed("entitle")),
        "paths.lsrk":(join(base),"\n"+text("sdk.lsrk")+"\n"+fixed("archive","link","source","fixtures")+private[:extra]+text("oracle/stream.lsrk")),
        "sdk.lsrk":(join(base+["paths.lsrk"]),"\n"+fixed("fold")+private[:extra]+text("oracle/stream.lsrk")),
        "hooks.lsrk":(join(core)+prelude+text("minimum.lsrk"),"\n"+fixed("deployment","hook","prefix","text","blur")),
        "minimum.lsrk":(join(core)+prelude,"\n"+sources+"\n"+fixed("deployment")+text("oracle/minimum.lsrk")),
        "hosts.lsrk":(join(core)+prelude+helper,"\n"+private[extra:]+"\n"+fixed("video")+text("oracle/host_refusal.lsrk")),
        "verify.lsrk":(join(core)+prelude,"\n"+probes("test_link_verify_")),
        "progress.lsrk":(join(core)+prelude+text("link.lsrk"),"\n"+text("oracle/progress.lsrk")),
        "link.lsrk":(join(core)+prelude,"\n"+fixed("guard")+"\n"+probes("test_link_piece_")+"\n"+probes("test_link_flags_")+text("oracle/job.lsrk"))
    }
