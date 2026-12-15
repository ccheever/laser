"""Trace the first entry to each local K body during the observed Rust run."""
import os
from pathlib import Path
import re
import subprocess

PRELUDE = r"""
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>

static void loader_record_entry(const char *name) {
    FILE *log = fopen(getenv("LOADER_ENTRIES"), "a");
    if (!log || fprintf(log, "%s\n", name) < 0 || fclose(log)) abort();
}
"""
DEFINITION = re.compile(r"^(?:static )?uint32_t (?:laser|launch)_(loader_\w+)\(.*?\) \{", re.M)

def instrument(directory):
    def entry(match):
        return match[0] + """
    static atomic_flag visited = ATOMIC_FLAG_INIT;
    if (!atomic_flag_test_and_set(&visited)) loader_record_entry("%s");""" % match[1]
    declared = set()
    for module in ("loader", "launch"):
        code = (directory/f"{module}.c").read_text()
        declared.update(DEFINITION.findall(code))
        src = directory/f"observed_{module}.c"
        src.write_text(PRELUDE + DEFINITION.sub(entry, code))
        obj = src.with_suffix(".o")
        subprocess.run([os.environ.get("CC","clang"),"-std=c11","-O3","-ffp-contract=off",
                        "-c",src,"-o",obj],check=True)
        subprocess.run([os.environ.get("AR","ar"),"rcs",directory/f"libobserved_{module}.a",obj],check=True)
    return declared

def functions():
    return {p.name: sorted(re.findall(r"^(?:pub )?fn (loader_\w+)\(", p.read_text(), re.M))
            for p in sorted(Path(".").glob("*.lsrk"))}

def coverage(log):
    called = set(log.read_text().splitlines())
    return {name:dict(called=sorted(called.intersection(names)),missed=sorted(set(names)-called))
            for name,names in functions().items()}
