from pathlib import Path
import platform, re
from mutations import reachable

def module(n):
    src=Path(n+".lsrk").read_text()
    # Base 006 SHA uses two spaces per level. A joined unit needs
    # one indentation convention across all dependencies.
    return re.sub(r'(?m)^(?:  )+',lambda m:"\t"*(len(m[0])//2),src)

def join(names):
    return '\n'.join(module(n) for n in names)

# Rust's f64 min and max keep a different operand of an equal pair on
# x86-64 and on AArch64, so the colour port keeps one constant per target
# (as examples/exact3/svg-parse/join.sh selects it). Build for the host.
def tie(machine=None):
    machine=(machine or platform.machine()).lower()
    return 'color/platform_x86_64' if machine in ('x86_64','amd64') else 'color/platform'

def library(machine=None):
    deps=[]
    for group,names in [
        ('grants','types sha256 typed ucd unicode text paths process presence vocabulary codec sets subsumes json'),
        ('seam','grants'),
        ('plan','types reader bytecode decode layout'),
        ('analysis','common viewport types plan code format media viewport_reads'),
        ('base','fields ascii text radix pull number codec json digest'),
        ('schema','types common symbols node rows rom vocabulary numbers metrics'),
        ('num','records utf8 decimal writer digits text lib'),
        ('svg','types color/types color/named '+tie(machine)+' color/common color/syntax color/parse text color'),
    ]:
        deps.extend('vendor/'+group+'/'+n for n in names.split())
    vendor=re.sub(r'(?m)^from .* import .*$', '', join(deps)).replace('@export_abi','')
    # Motion and SVG depend on different revisions of color. Give
    # Motion's private color symbols a module prefix in the joined unit.
    motion=Path("vendor/motion")
    colors=motion/"vendor/color"
    names=[str(colors/Path(f).stem) for f in (colors/"join").read_text().split()]
    layer=join(names)
    identifiers=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum) (\w+)',layer)
    layer+='\n'+join(str(motion/n) for n in "types velocity word easing math spring property transition color_css color parse animation animation_schedule animation_parse".split())
    layer=re.sub(r'\b('+'|'.join(identifiers)+r')\b',r'motion_local_\1',layer)
    vendor+='\n'+layer.replace('@export_abi','')
    local=join('schema types json lib capabilities uses activation roles writer decorations bridge design head fonts props styles wake theme keyframes layout structure debug paint'.split())
    return reachable(vendor,local)
