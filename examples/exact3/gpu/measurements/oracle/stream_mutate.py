import sys
from pathlib import Path
from quick import replay
from arms import assemble

def contents(name):
    return Path(name+".lsrk").read_text().replace("pub record ","record ")+"\n"

body=assemble("order")+contents("pages")+contents("admit")
tests=contents("oracle/api")+contents("oracle/diagnostics")
if sys.argv[1]!="admit":
    body+=contents("stream")
    if sys.argv[1]=="stream": tests=""
    tests+=contents("oracle/stream")
if sys.argv[1]=="all": tests+=contents("oracle/stream_regress")
replay(body,tests)
