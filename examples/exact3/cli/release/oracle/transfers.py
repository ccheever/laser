"""The earlier fault batches need only the implementation they exercise."""
import importlib
from pathlib import Path

# Each new module consumes earlier declarations. None exports a symbol
# used by the earlier controllers. Test the consumers separately.
EXTRA = ('archive', 'catalog_writer', 'session_rows', 'build_record', 'migration_session', 'provider_commit', 'session_next', 'receipt_fields')


def vectors(oracle):
    return '\n'.join(importlib.import_module('vectors_' + name).replay(oracle) for name in EXTRA)
