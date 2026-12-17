"""Tide driver, block contracts and linked arm64 image inspection."""
import sys

import argparse
from hashlib import sha256
from pathlib import Path
import re
import struct
import subprocess
import tempfile

from source import Program
from machine import asm, decode, valid, Error, need, show, Terms, branch


def hexfield(token):
    need(re.fullmatch(r"[0-9a-fA-F]{1,8}|-",token),f"expected hex or -, got {token}")
    return int(token,16) if token!="-" else None


class Schedule:
    def __init__(self, func):
        self.func = func
        self.patches = {}
        self.raw = b""
        if func.lock:
            self.raw = func.lock.read_bytes()
            self.parse()
        self.code,self.offsets = {},{}
        self.size = 0
        for label, original in func.blocks.items():
            self.offsets[self.size] = label
            code = original
            if label in self.patches:
                code = [inst for _,_,inst in self.patches[label]]
                need(code, f"empty replacement {label}")
                try:
                    Terms().prove(original,code)
                except Error as e:
                    raise Error(f"{func.lock}: {func.name} {label} (source line {func.lines[label]}): {e}") from None
            self.size += 4*len(code)
            self.code[label] = code

    def parse(self):
        label = None
        for no,raw in enumerate(self.raw.decode("ascii").splitlines(),1):
            tokens = raw.partition("#")[0].split()
            if not tokens:
                continue
            try:
                if tokens[0].startswith("@"):
                    label = tokens[0]
                    need(len(tokens)==1 and label in self.func.blocks and label not in self.patches,
                         f"unknown or duplicate block {label}")
                    self.patches[label] = []
                else:
                    need(label and len(tokens)>=3, "expected @label then OFFSET WORD opcode operands")
                    inst = tuple(int(x) if x.isdecimal() else x for x in tokens[2:])
                    valid(inst)
                    if inst[0] in branch:
                        need(inst[-1] in self.func.blocks, f"unknown target {inst[-1]}")
                    self.patches[label].append((hexfield(tokens[0]),hexfield(tokens[1]),inst))
            except Error as e:
                raise Error(f"{self.func.lock}:{no}: {e}") from None
        need(self.patches,f"{self.func.lock}: no blocks selected")

    def assembly(self):
        prefix = "LTide_"+self.func.name+"_"
        name = "_"+self.func.name
        yield ".text"
        yield ".p2align 4"
        yield ".globl "+name
        yield name+":"
        for label,block in self.code.items():
            yield prefix+label[1:]+":"
            for inst in block:
                yield "    "+asm(inst,prefix)

    def inspect(self, data, listing=False):
        offset = 0
        if listing:
            print(f"# {self.func.name}    local stack 0 B    caller argument area used {self.func.stack} B")
        for label,code in self.code.items():
            loc = f"{self.func.name} {label} (source line {self.func.lines[label]})"
            if listing:
                print(f"{label}   # source line {self.func.lines[label]}")
            physical = []
            for i,inst in enumerate(code):
                w, = struct.unpack_from("<I",data,offset)
                try:
                    actual = decode(w,offset,self.offsets)
                    valid(actual)
                    # LLVM's canonical encoding of ADD shifted by zero.
                    expected = ("add",*inst[1:4]) if inst[0]=="addr" and inst[-1]==0 else inst
                    need(actual==expected,f"expected '{show(inst)}', got '{show(actual)}'")
                    if label in self.patches:
                        off,word,_ = self.patches[label][i]
                        need(off is None or off==offset, f"requested offset {off:x}" if off is not None else "")
                        need(word is None or word==w, f"requested word {word:08x}" if word is not None else "")
                    physical.append(actual)
                except Error as e:
                    raise Error(f"{loc} +{offset:04x} word {w:08x}: {e}") from None
                if listing:
                    print(f"{offset:04x} {w:08x} {show(actual)}")
                offset += 4
            try:
                Terms().prove(self.func.blocks[label],physical)
            except Error as e:
                raise Error(f"{loc}: {e}") from None


class Image:
    """Ordinary thin, unstripped Mach-O objects and final executables."""
    def __init__(self, data, linked):
        self.data = data
        magic,cpu,_,kind,ncmd,size,_,_ = struct.unpack_from("<8I",data)
        need((magic,cpu,kind)==(0xfeedfacf,0x100000c,2 if linked else 1),
             "expected thin arm64 "+("executable" if linked else "object"))
        pos = 32
        sections = [None]
        table = None
        for _ in range(ncmd):
            cmd,sz = struct.unpack_from("<II",data,pos)
            need(8<=sz<=32+size-pos<=len(data), "bad load command extent")
            if cmd==2:
                need(table is None and sz==24,"bad symbol table")
                table = struct.unpack_from("<4I",data,pos+8)
            elif cmd==0x19:
                _,_,segment,vm,vmsize,base,length,_,prot,count,_ = struct.unpack_from("<II16s4Q4I",data,pos)
                need(72+80*count<=sz,"bad sections")
                for j in range(count):
                    item = struct.unpack_from("<16s16sQQI",data,pos+72+80*j)
                    name,seg,addr,extent,off = item
                    name,seg = name.rstrip(b"\0"),seg.rstrip(b"\0")
                    if linked and name in (b"__text",b"__tide") and seg==b"__TEXT":
                        need(segment.rstrip(b"\0")==seg and prot==5 and
                             0<=addr-vm==off-base and addr+extent<=vm+vmsize and
                             off+extent<=base+length<=len(data),"unexpected text mapping")
                    sections.append((name,seg,addr,extent,off))
            pos += sz
        need(pos==32+size and table is not None,"missing symbols, retain unstripped image")
        off,nsyms,strings,nbytes = table
        need(off+nsyms*16<=len(data) and strings+nbytes<=len(data),"invalid symbol extent")
        self.symbols = {}
        for i in range(nsyms):
            si,typ,sec,_,addr = struct.unpack_from("<IBBHQ",data,off+16*i)
            if typ!=15:
                continue
            need(si<nbytes and 0<sec<len(sections),"bad symbol index")
            end = data.find(b"\0",strings+si,strings+nbytes)
            need(end>=0,"unterminated symbol")
            name = data[strings+si:end]
            need(name not in self.symbols,"duplicate external definition")
            self.symbols[name] = sections[sec],addr

    def read(self,name,length,section=b"__text"):
        sym = ("_"+name).encode()
        need(sym in self.symbols, f"missing symbol {name}, check input and retained symbols")
        (sect,seg,addr,extent,off),at = self.symbols[sym]
        need((sect,seg)==(section,b"__TEXT") and at%16==0 and
             addr<=at and at+length<=addr+extent and off+extent<=len(self.data),
             f"bad extent, alignment or section for {name}")
        return self.data[off+at-addr:off+at-addr+length]


class Bundle:
    def __init__(self,path):
        program = Program(path)
        self.plans = [Schedule(f) for f in program.compiled]
        h = sha256()
        for part in [program.raw]+[plan.raw for plan in self.plans]+[
                Path(__file__).with_name(file+".py").read_bytes() for file in ("source","machine","tide")]:
            h.update(struct.pack("<Q",len(part)))
            h.update(part)
        self.digest = h.digest()
        self.tag = "_tide_stamp_"+self.plans[0].func.name

    def assemble(self):
        lines = [line for plan in self.plans for line in plan.assembly()]
        lines.extend([".section __TEXT,__tide,regular,no_dead_strip", ".p2align 4",
                      ".globl _"+self.tag,"_"+self.tag+":",".byte "+",".join(map(str,self.digest)),""])
        with tempfile.TemporaryDirectory() as tmp:
            obj = Path(tmp)/"output.o"
            result = subprocess.run(["clang","-arch","arm64","-c","-x","assembler","-o",str(obj),"-"],
                                    input="\n".join(lines).encode())
            need(result.returncode==0,"assembly failed")
            return obj.read_bytes()

    def verify(self, blob, linked=False, listing=False, only=None):
        need(only is None or any(p.func.name==only for p in self.plans), f"unknown entry {only}")
        image = Image(blob,linked)
        need(image.read(self.tag,32,b"__tide")==self.digest,"stale source, lock or compiler stamp")
        for plan in self.plans:
            data = image.read(plan.func.name,plan.size)
            plan.inspect(data,listing and (only is None or only==plan.func.name))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    commands = p.add_subparsers(required=True,dest="command")
    for name in ("build","inspect","check"):
        sub = commands.add_parser(name)
        sub.add_argument("source",type=Path)
        if name=="build":
            sub.add_argument("-o",required=True,type=Path)
        if name=="inspect":
            sub.add_argument("--only")
        if name=="check":
            sub.add_argument("image",type=Path)
    args = p.parse_args()
    bundle = Bundle(args.source)
    if args.command=="check":
        bundle.verify(args.image.read_bytes(),linked=True)
        print("verified",args.image,*[f"{p.func.name} ({p.size} B)" for p in bundle.plans])
    else:
        blob = bundle.assemble()
        bundle.verify(blob,listing=args.command=="inspect",only=getattr(args,"only",None))
        if args.command=="build":
            need(args.o.suffix==".o","use an .o destination")
            args.o.write_bytes(blob)


if __name__=="__main__":
    try:
        main()
    except (Error, OSError, ValueError, SyntaxError, RecursionError, struct.error) as e:
        sys.exit(f"tide: {e}")
