"""Use the color and role owners' K adapters inside scratch registry modules."""
from pathlib import Path

def install(root):
    owner=Path(__file__).resolve().parents[2]
    colors=owner/'colors/oracle'
    path=root/'style/color_parse.rs'
    css=(colors/'color_parse.rs').read_text()
    with path.open('a') as f:
        f.write('\nimpl Color {\n'+css[css.index('    pub(super) fn k_css'):])
    path=root/'style/wide.rs'
    s=path.read_text()
    s=s[:s.index('impl WideValue {')]+s[s.index('/// What this host'):]
    s=s[:s.index('pub fn parse_written')]+s[s.index('pub use marks::'):]
    path.write_text(s+'\n'+(colors/'wide.rs').read_text())
    path=root/'style/profiled.rs'
    path.write_text(path.read_text().split('/// '+chr(96)+'color(--name')[0]+(colors/'profiled.rs').read_text())
    path=root/'style/roles.rs'
    s=path.read_text()
    start=s.index('pub fn parse_platform(')
    stop=s.index('\n}',start)+2
    role=(owner/'roles/oracle/role.rs').read_text()
    path.write_text(s[:start]+role[role.index('pub fn parse_platform('):]+s[stop:]+'\nuse laser_style as k;\n')
