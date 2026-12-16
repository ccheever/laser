"""Run the lead campaign with a CPU limit on divergent release probes."""
import sys
from pathlib import Path
script=Path("oracle/group_audit.py")
code=script.read_text()
# Keep kmutate's normal wall timeout. A mutated loop that fails to return
# exhausts the child CPU limit, so its driver rejects the program.
mark="p=Path('probe.lsrk')"
assert code.count(mark)==1
code=code.replace(mark, "import resource\nresource.setrlimit(resource.RLIMIT_CPU,(15,16))\n"+mark)
code=code.replace('"--jobs", "1"', '"--jobs", "2"')
exec(compile(code,str(script),"exec"))
