"""Import every owned Lean module into the exact admission-audit closure."""
# @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit all owned declarations, including unused support.
from pathlib import Path
root = Path(__file__).resolve().parent / 'SClean'
# Audit modules at any depth (row audits included) import the closure; they are checks, not support.
excluded = {'All', 'Audit', 'Axioms', 'StatementPins'}
modules = sorted('.'.join(p.relative_to(root).with_suffix('').parts)
                 for p in root.rglob('*.lean')
                 if p.stem not in excluded)
text = '\n'.join('import SClean.' + name for name in modules)
text += '\n\n-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — complete owned source import closure.\n'
(root / 'All.lean').write_text(text)
print('Owned module imports:', len(modules))
