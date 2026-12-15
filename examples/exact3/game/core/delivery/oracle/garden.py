"""Use the lead's exact Garden comparison with a controllable draw provider.

The real Garden always allocates enough rows and its healthy draws never
repeat. Run the same checks against broken histories as negative controls.
"""
from pathlib import Path
import re

text = Path('base/roll_at.lsrk').read_text()
law = text[text.index('fn gc_garden_law'):]
law = law.replace('gc_garden_law(fault: bool)', 'gc_delivery_compare(fault: bool, scenario: u32)')
law = law.replace('gc_garden(late:', 'gc_delivery_fixture(scenario:, late:')
law = re.sub(r'gc_garden_law\((true|false)\)', r'gc_delivery_compare(fault: \1, scenario: 0)', law)
law = re.sub(r'pub fn test_gc_\w+\(', lambda _, names=iter(['played', 'seeded']):
             'fn gc_delivery_fixture_' + next(names) + '(', law)
print(law)
