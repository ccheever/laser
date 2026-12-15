"""Exercise the same owner body at the arena and ticket limits."""
from pathlib import Path


def with_limits(source):
    owner = source[source.index('owner GcScratchLoans:'):]
    short = owner.replace('owner GcScratchLoans:', 'owner GcLastScratch:')
    short = short.replace('arena_new(0)', 'arena_new(16)')
    short = short.replace('issued: u64=0', 'issued: u64=18446744073709551613')
    # Force just the count input to its first non-representable value.
    # No wide allocation or change to the checked size calculation.
    wide = owner.replace('owner GcScratchLoans:', 'owner GcWideScratch:')
    wide = wide.replace('gc_scratch_words(entries.len)', 'gc_scratch_words(715827882)')
    return source + short + wide + Path(__file__).with_name('limits.lsrk').read_text()
