from pathlib import Path
print("pub fn test_cs_walk_empty() -> bool:")
print("  var pairs: FixedArray[u32, 2]=fixed_new()")
for line in sorted(set(Path("binds.txt").read_text().splitlines())):
    n,empty=line.split()
    print(f"  pairs[1]={n}")
    print(f"  if cs_binds_is_empty(names: 0, single: CS_NONE, index: CS_NONE, ranges: pairs.as_slice())!={empty}: return false")
print("  return true")
