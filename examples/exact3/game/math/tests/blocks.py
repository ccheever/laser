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


if __name__ == '__main__':
    for i in range(20):
        seed=advance(7, i*100000*3, True)
        print(f"pub fn test_gm_mix_{i}() -> bool:\n\treturn gm_mix_block({seed})")
    for i in range(10):
        seed=advance(0x71932ac5, i*100000)
        print(f"pub fn test_gm_root_{i}() -> bool:\n\treturn gm_sqrt_block({seed})")
    for i in range(40):
        seed=advance(0x1932ac57, i*25000*4)
        for fault,want in [(0,0),(2,7)]:
            print(f"pub fn test_gm_norm_{fault}_{i}() -> bool:\n\treturn gm_normal_cases(fault: {fault}, start: {seed})=={want}")
