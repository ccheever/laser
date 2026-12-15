# Retain the trait, type declarations, public scalar constants and original tests.
p=dest/'src/lib.rs'
def section(path,*ranges):
    lines=path.read_text().splitlines(True)
    return ''.join(''.join(lines[a-1:b]) for a,b in ranges)
p.write_text(header+section(p,(9,44),(59,99),(171,255))+(adapter/'api.rs').read_text())
m=dest/'src/execution_mode.rs'
t=m.read_text()
binary=work/"constants"
run("rustc","--edition=2021","oracle/constants.rs","-L",work,"-l","static=bridge","-o",binary)
rules=run(binary)
e["rule_constants_sha256"]=sha(rules.encode())
m.write_text(t[:t.index('impl GlobalRule')]+'use GlobalAccess::*;\n'+rules+(adapter/'mode.rs').read_text()+t[t.index('#[cfg(test)]'):])
