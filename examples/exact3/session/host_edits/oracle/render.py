from pathlib import Path


def replay():
    return lookup()+private()+vectors()+"\n"+Path("oracle/parts.lsrk").read_text()


def lookup():
    lines = Path("oracle/lookup.txt").read_text().splitlines()
    rows = [list(map(int, x.split()[1:])) for x in lines if x.startswith("row ")]
    tests = []
    for n in sorted({int(x.split()[1]) for x in lines if x.startswith("lookup ")}):
        tests.append(f"pub fn test_ses_host_lookup_{n}() -> bool:")
        tests.append(f"\tvar rows: FixedArray[SesHostVisit,{max(1,n)}]=fixed_new()")
        for i, (point, arg) in enumerate(rows[:n]):
            tests.append(f"\trows[{i}]=SesHostVisit(point:{point},link:ses_host_saved_link(inverse:0,argument:{str(bool(arg)).lower()}),present:1)")
        for line in lines:
            if line.startswith(f"lookup {n} "):
                _, _, index, want = line.split()
                point=int(index)+1
                if not any(p==point for p,_ in rows[:n]):
                    assert want=="0"
                    want="-1"
                tests.append(f"\tif ses_host_visit(rows:rows.as_slice(),count:{n},point:{point})!={want}: return false")
        tests.append("\treturn true\n")
        # Hosting's shared rows answer the same Rust vectors. The slot is
        # the one-based row when the saved splice is an argument, else 0.
        tests.append(f"pub fn test_ses_host_shared_lookup_{n}() -> bool:")
        tests.append(f"\tvar rows: FixedArray[SesAcceptedEdit,{max(1,n)}]=fixed_new()")
        for i, (point, arg) in enumerate(rows[:n]):
            tests.append(f"\trows[{i}]=SesAcceptedEdit(serial:{i},checkpoint:{point},inverse:0,splice:{i+1 if arg else 0})")
        for line in lines:
            if line.startswith(f"lookup {n} "):
                _, _, index, want = line.split()
                tests.append(f"\tif ses_host_argument(rows:rows.as_slice(),count:{n},index:{index})!={want}: return false")
        tests.append("\treturn true\n")
    tests.append("""pub fn test_ses_host_wide_lookup() -> bool:
	var rows: FixedArray[SesHostVisit,3]=fixed_new()
	let arg=ses_host_saved_link(inverse:0,argument:true)
	let inverse=ses_host_saved_link(inverse:4294967297,argument:true)
	if arg.argument!=1 or inverse.inverse!=4294967297 or inverse.argument!=0: return false
	rows[0]=SesHostVisit(point:4294967296,link:arg,present:0)
	rows[1]=SesHostVisit(point:4294967296,link:arg,present:1)
	rows[2]=SesHostVisit(point:18446744073709551615,link:arg,present:1)
	if ses_host_visit(rows:rows.as_slice(),count:3,point:4294967296)!=0: return false
	if ses_host_visit(rows:rows.as_slice(),count:2,point:18446744073709551615)!=-1: return false
	if ses_host_visit(rows:rows.as_slice(),count:3,point:18446744073709551615)!=3: return false
	if ses_host_head(count:4294967296,current:0,previous:0,has_source:true,inverse:false)!=4294967297: return false
	if ses_host_head(count:18446744073709551615,current:0,previous:0,has_source:true,inverse:false)!=0: return false
	var shared: FixedArray[SesAcceptedEdit,3]=fixed_new()
	shared[0]=SesAcceptedEdit(serial:0,checkpoint:4294967295,inverse:0,splice:0)
	shared[1]=SesAcceptedEdit(serial:1,checkpoint:4294967295,inverse:0,splice:2)
	shared[2]=SesAcceptedEdit(serial:2,checkpoint:0,inverse:0,splice:3)
	if ses_host_argument(rows:shared.as_slice(),count:3,index:4294967294)!=0: return false
	if ses_host_argument(rows:shared.as_slice(),count:3,index:4294967295)!=0: return false
	return ses_host_argument(rows:shared.as_slice(),count:2,index:4294967294)==0
""")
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
