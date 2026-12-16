"""Optional target execution. Cargo's linker and runner also serve direct probes."""
import os, re
from pathlib import Path


class Target:
    def __init__(self, report):
        self.cc = os.environ.get("EXACT3_TARGET_CC")
        self.triple = ""
        self.runner = []
        self.rustc = []
        self.report = report
        if self.cc:
            self.triple = os.environ["CARGO_BUILD_TARGET"]
            prefix = "CARGO_TARGET_" + self.triple.upper().replace("-", "_")
            self.runner = [os.environ[prefix + "_RUNNER"]]
            self.linker = os.environ[prefix + "_LINKER"]
            self.rustc = ["--target", self.triple, "-C", "target-feature=+crt-static",
                          "-C", "linker=" + self.linker]
            report["target"] = dict(triple=self.triple, execution=os.environ["EXACT3_TARGET_DESCRIPTION"],
                                    host_tools="Laser, Lean, three arms, mutation replay, Node and Cargo")

    def redact(self, command):
        if self.cc:
            for path, key in [(self.cc, "CC"), (self.linker, "LINKER"), (self.runner[0], "RUNNER")]:
                command = command.replace(path, "$TARGET_" + key)
        return command

    def compile(self, run, path):
        obj = path.with_suffix(".o")
        run(self.cc, "-std=c11", "-O3", "-fno-strict-aliasing", "-c", path, "-o", obj)
        return obj

    def library(self, run, dest):
        if self.cc:
            obj = self.compile(run, dest / "painted.c")
            lib = dest / "libpainted.a"
            lib.unlink()
            run("llvm-ar", "rcs", lib, obj)

    def tests(self, run, path, count):
        if not self.cc:
            return
        dest = path.parent
        names = re.findall(r"(?m)^pub fn (test_\w+)\(\) -> bool:", path.read_text())
        assert len(names) == count
        run(os.environ["LASER"], "build", path, "--lean", "--release", "--emit-abi", dest,
            "--static-lib", dest / ("lib" + path.stem + ".a"))
        driver = dest / ("check_" + path.stem + ".c")
        driver.write_text('#include "' + path.stem + '.c"\n#include <stdio.h>\n'
                          'int main(void) { bool ok = false;\n' + "".join(
            f'  if (laser_{name}(&ok) || !ok) {{ puts("{name}"); return 1; }}\n' for name in names)
                          + f'  puts("{count}"); return 0;\n}}\n')
        exe = driver.with_suffix("")
        run(self.linker, self.compile(run, driver), "-o", exe)
        assert int(run(*self.runner, exe).stdout) == count
        self.report["target"][path.stem] = count
