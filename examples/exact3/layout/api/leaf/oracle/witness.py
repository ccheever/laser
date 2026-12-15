"""Observe the emitted native K code only in the integration test archive."""
import re
from workspace import suite

# One byte per first visit in a process. Append atomically across test binaries.
# Keep the emitted library, Wasm, and the production adapter untouched.
PROBE = r"""
#include <fcntl.h>
#include <stdatomic.h>
#include <stdlib.h>
#include <unistd.h>
static void leaf_visit(unsigned char tag) {
    static atomic_uchar seen[256];
    if (atomic_exchange(&seen[tag], 1)) return;
    const char *path = getenv("LEAF_VISITS");
    if (!path) return;
    int fd = open(path, O_WRONLY | O_APPEND);
    if (fd < 0 || write(fd, &tag, 1) != 1 || close(fd)) abort();
}
"""

ENTRIES = ("la_leaf_call", "la_leaf_table_edit", "la_simple_tree_measured_leaf",
           "la_leaf_post_guard", "la_leaf_frame_intrinsic", "la_leaf_replaced_tag",
           "la_leaf_default_final")
OPS = {1: "measure", 2: "fixed", 3: "valid", 5: "post", 6: "offer",
       7: "cache", 8: "frame", 9: "intrinsic", 11: "local"}


def instrument(folder):
    src = (folder / "leaf.c").read_text()
    for i, name in enumerate(ENTRIES):
        header = rf"^uint32_t laser_{name}\([^\n]*\) \{{"
        visit = f"leaf_visit({32+i});"
        if name == "la_leaf_call":
            visit += " if (l_0.len && l_0.ptr[0] < 32) leaf_visit((unsigned char)l_0.ptr[0]);"
        src, count = re.subn(header, lambda m: m[0] + "\n    " + visit, src, flags=re.M)
        assert count == 1, (name, count)
    path = folder / "observed.c"
    path.write_text(PROBE + src)
    return path


class SkippedK(RuntimeError):
    def __init__(self, label, result):
        super().__init__(f"{label} never entered the emitted leaf K code")
        self.result = result


def witnessed(folder, work, package, *flags, env, label=None):
    path = folder / ((label or package) + ".visits")
    path.write_bytes(b"")
    result = suite(work, package, *flags, env={**env, "LEAF_VISITS": str(path)}, label=label)
    tags = set(path.read_bytes())
    if not tags:
        raise SkippedK(label or package, result)
    result["k_entries"] = [s for i, s in enumerate(ENTRIES) if i+32 in tags]
    result["k_calls"] = [s for i, s in OPS.items() if i in tags]
    print(label or package, result["k_entries"], result["k_calls"], flush=True)
    return result
