from pathlib import Path


def replay():
    return lookup()+private()+vectors()


def lookup():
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
    tests.append("pub fn test_ses_host_links() -> bool:")
    for line in lines:
        if line.startswith("head "):
            _, n, c, p, src, inv, want = line.split()
            tests.append(f"\tif ses_host_head(count:{n},current:{c},previous:{p},has_source:{src},inverse:{inv})!={want}: return false")
    tests.append("\treturn true\n")
    for i in range(8):
        a,b,c = (str(bool(i&mask)).lower() for mask in (4,2,1))
        tests.append(f"pub fn test_ses_host_saved_{i}() -> bool:")
        want = str(i in (4,6,7)).lower()
        tests.append(f"\treturn ses_host_saved(has_splice:{a},argument:{b},replay:{c})=={want}\n")
    return "\n".join(tests)+"\n"


def private():
    import runpy
    f=runpy.run_path("oracle/flow.py")
    return f["flow"]()+f["undo"]()+runpy.run_path("oracle/messages.py")["messages"]()+Path("oracle/private.lsrk").read_text()


def vectors():
    import runpy
    return runpy.run_path("oracle/vectors.py")["vectors"]()
