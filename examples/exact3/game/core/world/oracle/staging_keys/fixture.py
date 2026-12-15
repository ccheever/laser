"""Generate the test-only budget variant from the implementation under test."""
from pathlib import Path


def with_budget(owner):
    short = owner.replace('owner GcStageKeys:', 'owner GcShortKeys:')
    short = short.replace('arena_new(0)', 'arena_new(8)')
    return owner + short + Path(__file__).with_name('budget.lsrk').read_text()
