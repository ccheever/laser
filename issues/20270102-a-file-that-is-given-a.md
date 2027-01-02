# A file that is given a name which it has itself is told it expected a name

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2027-01-02

```
// disk.lsr
const AT = 0x0a000000
raw record Disk at AT, 512: shared word: u32
// kernel.lsr
use disk as mine with AT = 0x0a003e00
```

[observed] This ends with `kernel.lsr:1: expected a name, found '0x0a003e00'`.
The number is fine. What is wrong is that the file has an `AT` of its own, and
what a file is given must not be there yet. Without `const AT` it works. The
line should say that, and name the constant.
