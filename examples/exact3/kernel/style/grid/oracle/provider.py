"""Add only the libm declarations missing from the shared shape provider."""
from pathlib import Path
import runpy
from focus import decl, focus

def providers(source):
    shared=runpy.run_path(str(Path(__file__).resolve().parents[2]/'shapes/oracle/provider.py'))['providers'](source)
    names={m[1] for m in decl.finditer(shared)}
    power=source(['vendor/base/snapshot/007/libm/power'])
    marker='\n// grid powers\n'
    used=focus(power+marker, marker, 'base_m_pow')
    items=list(decl.finditer(used))
    return ''.join(used[m.start():items[i+1].start() if i+1<len(items) else None]
                   for i,m in enumerate(items) if m[1] not in names)
