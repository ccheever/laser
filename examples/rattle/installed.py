"""Read linked Arm64 text with LLVM and walk direct successors of one tiny export."""
from build import HERE, Path, digest, json, once, run, subprocess, sys
import re

# @ref LLP 0050.001.007#four-questions-on-the-same-link
REQUEST = [0xad400d22, 0xad401544, 0x4e621c02, 0x4e631c23, 0x4ea41c40, 0x4ea51c61]
PLAIN = set("add sub subs cmp tst mov ubfiz movi.2d ldp bic.16b orr.16b stp ldr str "
            "fmov lsl mov.d adrp ldrb strb and nop and.16b ccmn ccmp cmeq.4s cmn cset "
            "dup.2d dup.4s eor.16b ext.16b ld1.d ldur lsr mvn orn.16b orr orr.8b sshll.2d sshll2.2d".split())


def read(image, symbol):
    text = subprocess.check_output(["llvm-objdump", "--disassemble-symbols=_"+symbol, image],
                                   text=True)
    [start] = re.findall(r"^([a-f0-9]+) <_"+symbol+r">:$", text, re.M)
    entries = re.findall(r"^([a-f0-9]+): ([a-f0-9]{8})\s+([^\s]+)", text, re.M)
    entry = int(start, 16)
    if not entries or [int(a,16) for a,_,_ in entries] != [entry+4*i for i in range(len(entries))]:
        raise ValueError("incomplete disassembly")
    return entry, [(int(word,16), op) for _, word, op in entries]


def signed(value, bits):
    sign = 1 << (bits-1)
    return (value & (sign-1)) - (value & sign)


def check(code):
    words = [word for word,_ in code]
    sites = [i for i in range(len(code)) if words[i:i+len(REQUEST)]==REQUEST]
    if len(sites) != 1:
        raise ValueError("wrong sequence count")
    site = sites[0]
    pending, seen = [0], set()
    edges = 0
    while pending:
        i = pending.pop()
        if not 0 <= i < len(code):
            raise ValueError("unresolved edge")
        if i in seen:
            continue
        seen.add(i)
        word, op = code[i]
        if word == 0xd65f03c0:
            continue
        if word >> 26 == 5:
            target = i + signed(word,26)
        else:
            pending.append(i+1)
            if word & 0xff000010 == 0x54000000 or word & 0x7e000000 == 0x34000000:
                target = i + signed(word>>5,19)
            elif word & 0x7e000000 == 0x36000000:
                target = i + signed(word>>5,14)
            elif op in PLAIN:
                continue
            else:
                raise ValueError(f"unsupported {op}")
        if site < target < site+len(REQUEST):
            raise ValueError("partial entry")
        edges += 1
        pending.append(target)
    if site not in seen:
        raise ValueError("unreachable")
    return site, len(seen), edges


def negatives(code, site):
    # Offline substitutions in decoded records only. Never write an executable.
    for index, replacement, reason in [
        (0,(0xd65f03c0,"ret"),"unreachable"),
        (0,(0x14000000 | (site+1),"b"),"partial entry"),
        (0,(0x14000000 | (len(code)+1),"b"),"unresolved edge"),
        (0,(0xd61f0000,"br"),"unsupported br"),
        (site,(REQUEST[0]^32,"ldp"),"wrong sequence count"),
    ]:
        changed = code.copy()
        changed[index] = replacement
        try:
            check(changed)
        except ValueError as error:
            if str(error) == reason:
                continue
            raise
        raise ValueError("accepted "+reason)


def report(image, name):
    start, code = read(image, name)
    site, visited, jumps = check(code)
    print(image.name, name, digest(image.read_bytes()), hex(start), hex(start+4*site),
          "instructions", len(code), "visited", visited, "branches", jumps, flush=True)
    negatives(code, site)
    if name.endswith("_solve"):
        print("preceding", " ".join(f"{word:08x}/{op}" for word,op in code[site-5:site]))


def trial(w):
    record = json.loads((w/"exact/out/selection.json").read_text())
    [sel] = record["assembly"]["selections"]
    if sel["function"] != "step" or [int(x,16) for x in sel["words"]] != REQUEST:
        raise ValueError("selection mismatch")
    if record["caller_verified"] or record["linked_verified"]:
        raise ValueError("review changed proof boundary")
    for name in ["laser_run","guard_run","skip_run","laser_solve","guard_solve"]:
        report(w/"bench",name)
    for arm in ("exact","skip"):
        out = w/arm/"out"
        symbol = "laser_run" if arm=="exact" else "skip_run"
        for opt in ("-O2","-O3"):
            exe = w/(arm+opt)
            run("clang",opt,"-I",out,"-Dlaser_run="+symbol,HERE/"probe.c",out/"carry.c","-o",exe)
            report(exe,symbol)
            for n in [0,3,4,8]:
                run(exe,str(n))
        # Separate link. The counter observes source placement around the
        # volatile inline sequence in this image only.
        traced = "volatile unsigned visits;\n"+once((out/"carry.c").read_text(),
            "__asm__ volatile(", "visits++;\n    __asm__ volatile(")
        (w/"traced.c").write_text(traced)
        probe = once((HERE/"probe.c").read_text(), '#include "carry.h"',
                     '#include "carry.h"\nextern volatile unsigned visits;')
        probe = once(probe, "assert(reply", "assert(visits == (unsigned)atoi(argv[2]));\n    assert(reply")
        (w/"observe.c").write_text(once(probe, "argc == 2","argc == 3"))
        exe = w/(arm+"-count")
        run("clang","-O3","-I",out,"-Dlaser_run="+symbol,w/"observe.c",w/"traced.c","-o",exe)
        report(exe,symbol)
        for n in [0,3,4,8]:
            count = max(0,n//4 - int(arm=="skip"))
            run(exe,str(n),str(count))
            print(arm, n, "visits", count)


if __name__ == "__main__":
    trial(Path(sys.argv[1]).resolve())
