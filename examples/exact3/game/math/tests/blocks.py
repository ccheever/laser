"""Emit contiguous K test blocks under Pilot's per-test fuel budget."""
def advance(x, steps, wide=False):
    a, c, mask = (6364136223846793005, 1442695040888963407, 2**64-1) if wide else (
        1664525, 1013904223, 2**32-1)
    while steps:
        if steps & 1:
            x = (a*x+c) & mask
        a, c = a*a & mask, (a+1)*c & mask
        steps >>= 1
    return x

