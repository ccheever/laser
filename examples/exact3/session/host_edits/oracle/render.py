from pathlib import Path


def replay():
    lines = Path("oracle/lookup.txt").read_text().splitlines()
    rows = [list(map(int, x.split()[1:])) for x in lines if x.startswith("row ")]
    tests = []
    for n in sorted({int(x.split()[1]) for x in lines if x.startswith("lookup ")}):
        tests.append(f"pub fn test_ses_host_lookup_{n}() -> bool:")
        tests.append(f"\tvar rows: FixedArray[SesAcceptedEdit,{max(1,n)}]=fixed_new()")
        for i, (point, arg) in enumerate(rows[:n]):
            tests.append(f"\trows[{i}]=SesAcceptedEdit(serial: {i},checkpoint: {point},inverse: 0,splice: {arg*(i+1)})")
        for line in lines:
            if line.startswith(f"lookup {n} "):
                _, _, index, want = line.split()
                tests.append(f"\tif ses_host_argument(rows: rows.as_slice(),count: {n},index: {index})!={want}: return false")
        tests.append("\treturn true\n")
    return "\n".join(tests)+"\n"
