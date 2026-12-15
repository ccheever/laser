from pathlib import Path
lines=Path("oracle/grid.tsv").read_text().splitlines()
for j in range(0,len(lines),12):
    print(f"pub fn test_cc_grid{j}() -> bool:")
    for line in lines[j:j+12]:
        a,b,c=line.split()
        print(f"\tif cc_grid(core: f64_from_bits({a}), reference: f64_from_bits({b}))!={c}: return false")
    print("\treturn true")
