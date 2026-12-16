"""Reproduce the public subset of the joined implementation without Rust."""
from pathlib import Path
import re
import sys

path=Path('shared/api.lsrk')
marker='// Retained engine operations\n'
records=set(('''CapabilityInfo Issuer ReplyEpoch Construction Capability Arrival Viewport SafeAreaInsets
ContentOwnerId OwnerSample ScrollTerms ScrollClearance SegmentRect ViewportFold LayoutRegions LayoutEnv
ViewportSample Range Target Acknowledgement Observation ShownInput Captured DrawSession DrawIncarnation
CanvasAcknowledgement DrawIdentity DrawBox DrawEnvironment DrawRequest DrawList CanvasDrawing CanvasPublication
Refusal WindowIntent ScrollMotion ScrollPosition Event Question Answered Work Call CallFailure DurableFailure
DurableWork DurableCompletion Reply Cause Turn Deadline ArmedDeadline ClockStep LiveClockStep ClockFiring
DialogCommand SessionInput SessionRecord EngineRequest EngineResult Dispatch ClockFields Read Write Source
''').split())
types=Path('types.lsrk').read_text()
parts=['// Generated public subset of the API. See oracle/shared.py.\n']
for name,body in re.findall(r'^(?:pub )?record Ea(\w+):\n((?:\t.*\n)+)',types,re.M):
    if name in records:
        parts.append('pub record Ea'+name+':\n'+body)
        records.remove(name)
assert not records,records
parts.append('sum EaRoute:\n\tAbsent\n\tHost\n\tDefault\n')
def section(name,start='',end=None):
    s=Path(name+'.lsrk').read_text()
    s=s[s.index(start):s.index(end) if end else len(s)]
    s=re.sub('(?m)^(@export_abi|from .* import .*)\n','',s)
    s=re.sub('(?m)^fn (?!ea_route\\()','pub fn ',s)
    parts.append(s.strip()+'\n')
section('model')
section('clock')
section('arrival')
section('viewport',end='// Portable transport')
section('reply_authority','const EA_COMPARE_SESSION','fn ea_admit(')
section('scene','fn ea_shown_input')
section('drawing',end='@export_abi')
section('engine')
prefix='\n'.join(parts)+'\n'+marker
if sys.argv[1:]==['--write']:
    path.write_text(prefix+path.read_text().split(marker)[-1])
else:
    assert path.read_text().startswith(prefix),'refresh shared/api.lsrk with oracle/shared.py --write'
