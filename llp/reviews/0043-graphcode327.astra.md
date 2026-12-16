# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode327.txt, SHA-256 aa0c99a2ad09058df2bf0909222196a389f95113a0fe2cc774602e2b39d065d5

**Blocker — nested edits reject legal sequenced reads.** Given the packet’s `bump` and `Counts`, add:

```text
fn sum(x:u32,y:u32) -> u32:
  return x+y
pub fn run(edit c:Counts) -> u32:
  return sum(x:c.total,y:bump(edit n:c.total))
```

Starting at 4 should return 9 and leave 5. `runtime_args` snapshots the first operand correctly, but `field_overlap` propagates the nested edit’s exclusivity to the enclosing call and emits LSR1003. Preserve exclusivity for direct writable arguments while allowing completed nested edits alongside ordinary outer reads.

**Compiler regression — quadratic overlap traversal.** Nest `sum(x:0,y:…)` N times around one `bump(edit n:c.total)`. Every enclosing call observes a changed `field_captures` counter and recursively rescans its entire subtree. Propagate resolved read/write summaries during elaboration to avoid repeated traversal.

For Rust comparisons, explicitly capture the earlier read and use checked arithmetic with staged writeback. Direct `&mut` alone omits failure semantics. K can eliminate temporary storage through scalar replacement while retaining the post-success commit.
