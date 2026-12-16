"""Use the same, unedited providers as the combined Apple graph."""
from pathlib import Path
import sys
sys.path.append(str(Path(__file__).resolve().parents[2]/'oracle'))
from projections import selected

def project(name,names):
    return selected(Path('..',name+'.lsrk').read_text(),names)

def base():
    return project('vendor/base/text','base_find base_scalar base_validate')

def devices():
    return (project('devices/common','at_devices_bad at_devices_put')+
            project('devices/commands','at_devices_args at_devices_arg at_simulator_screenshot'))

def selection():
    body=Path('../selection/styles.lsrk').read_text()
    return (project('selection/properties','at_selection_has_prop')+
            body[:body.index('// A heading suppresses')])

def math():
    return project('vendor/vector/vendor/libm/cube','base_m_abs')+project('vendor/vector/vendor/libm/roots','base_m_square_tail base_hypot')
