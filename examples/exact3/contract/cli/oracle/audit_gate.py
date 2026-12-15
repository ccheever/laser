"""Let the aggregate driver schedule integration once all libraries are ready."""
import os


def before_audit():
    # Standalone checks have no parent and always proceed immediately.
    if os.environ.pop('CLI_SCHEDULE_AUDIT', None):
        print('CLI_READY_FOR_AUDIT', flush=True)
        if input() != 'audit':
            raise RuntimeError('missing audit instruction from CLI driver')
