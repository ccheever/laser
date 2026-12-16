from matrix import *
from overlay import custom,plan
def read(n):return Path('blocks/oracle',n+'.rs').read_text()
modules,_=probes('blocks',plan,custom)
modules['controls/mod.rs']+='''
pub fn trees(){viewport_direction::trees();margins::trees();viewport_direction::viewport_names();}
pub fn margin_names(){margins::margin_names();}
pub fn displacement(n:&str)->i32{calculated_width::offset(n)}
'''
support=Path('styles/oracle/pack.rs').read_text()+'\n'+Path('generator/oracle/tree.rs').read_text().split('fn refusal')[0]
