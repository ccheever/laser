"""Split the original stream without changing any input, including i."""
seed=1
for first in range(0,200000,1000):
    print(f'pub fn test_space_roots_{first}() -> u32:\n\tfacets no_gc\n\treturn game_space_roots(seed: {seed}, first: {first}, limit: {first+1000})')
    for _ in range(1000):
        seed=(seed*6364136223846793005+1442695040888963407)&((1<<64)-1)
