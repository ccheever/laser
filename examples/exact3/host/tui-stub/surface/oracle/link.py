"""Keep K helpers in separately linked archives from colliding."""
import shutil
import subprocess


def localize(archive, owner=False):
    def symbols():
        text = subprocess.check_output(["nm", "-g", archive], text=True)
        return {parts[-1] for line in text.splitlines()
                if len(parts := line.split()) >= 3 and parts[-2] == "T"}

    before = symbols()
    public = set()
    for symbol in before:
        name = symbol[1:] if symbol.startswith("_") else symbol
        if (name.startswith("laser_host_") if owner else name == "laser_tui_wire_message"):
            public.add(symbol)
    assert public, (archive, sorted(before))
    mach = any(s.startswith("_") for s in public)
    tools = ("llvm-objcopy", "objcopy") if mach else ("objcopy", "llvm-objcopy")
    tool = next((path for name in tools if (path := shutil.which(name))), None)
    if not tool:
        tool = subprocess.check_output(["xcrun", "--find", "llvm-objcopy"], text=True).strip()
    if mach:
        # Older LLVM rejects --keep-global-symbol on Mach-O. Give helpers
        # archive-specific names, preserving the raw spelling of ABI exports.
        renamed = {s: "_" + archive.stem + "_" + s for s in sorted(before-public)}
        flags = [f"--redefine-sym={old}={new}" for old, new in renamed.items()]
        expected = public | set(renamed.values())
    else:
        flags = ["--keep-global-symbol="+s for s in sorted(public)]
        expected = public
    if flags:
        subprocess.run([tool, *flags, archive], check=True)
    assert symbols() == expected, archive


def mach_probe(tmp):
    """Exercise Darwin symbol names even on ELF hosts with cross tools."""
    import os
    from unittest.mock import patch
    tools = ["clang", "llvm-ar", "llvm-nm", "llvm-objcopy"]
    missing = [t for t in tools if not shutil.which(t)]
    if missing:
        return {"skipped": missing}
    root = tmp / "macho"
    root.mkdir(exist_ok=True)
    nm = root / "nm"
    nm.unlink(missing_ok=True)
    nm.symlink_to(shutil.which("llvm-nm"))
    source = b"int helper(void){return 1;} int laser_host_token(void){return helper();} int laser_tui_wire_message(void){return helper();}"
    subprocess.run(["clang", "-target", "arm64-apple-macos11", "-x", "c",
                    "-c", "-", "-o", "symbols.o"], input=source, cwd=root, check=True)
    result = {}
    for name in ("owner", "formatter"):
        archive = root / (name+".a")
        archive.unlink(missing_ok=True)
        subprocess.run(["llvm-ar","rcs",archive,"symbols.o"], cwd=root, check=True)
        with patch.dict(os.environ, PATH=str(root)+os.pathsep+os.environ["PATH"]):
            localize(archive, owner=name=="owner")
        result[name] = subprocess.check_output(["llvm-nm", "-g", archive], text=True).splitlines()
    return result
