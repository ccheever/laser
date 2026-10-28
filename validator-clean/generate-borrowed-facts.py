"""Emit bounded kernel checks for actual private-read equality prefixes."""
# @ref LLP 0002.003#34-producers — every producer-selected range is checked by Lean reduction.
from pathlib import Path

OUT = Path(__file__).resolve().parent / "SClean"
HEADER = """-- @ref LLP 0002.003#34-producers — kernel-check borrowed-read prefixes on the actual literal images.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
"""
for group in range(4):
    lines = ["import SClean.BorrowedReadCheck", "", f"namespace SClean.BorrowedReadFacts{group:02}", HEADER]
    for index in range(16 * group, min(57, 16 * (group + 1))):
        lines += [f"theorem chunk{index:02} : BorrowedReadCheck.chunk {index} = true := by decide +kernel", ""]
    lines += [f"end SClean.BorrowedReadFacts{group:02}", ""]
    (OUT / f"BorrowedReadFacts{group:02}.lean").write_text("\n".join(lines))

lines = [f"import SClean.BorrowedReadFacts{group:02}" for group in range(4)]
lines += ["", "namespace SClean.BorrowedReadComplete", HEADER,
          "set_option maxHeartbeats 1000000", "",
          "theorem chunks (index : Nat) (bound : index < 57) : BorrowedReadCheck.chunk index = true := by",
          "  have choices : " + " ∨ ".join(f"index = {index}" for index in range(57)) + " := by omega",
          "  rcases choices with " + " | ".join(f"h{index}" for index in range(57))]
for index in range(57):
    lines += ["  · subst index", f"    exact BorrowedReadFacts{index//16:02}.chunk{index:02}"]
lines += ["", "theorem checked (index : Nat) (bound : index < 901) : BorrowedReadCheck.check index = true := by",
          "  have chunkBound : index/16 < 57 := by omega",
          "  have checked := chunks (index/16) chunkBound",
          "  unfold BorrowedReadCheck.chunk at checked",
          "  have offsetBound : index%16 < (Array.range (min 16 (901-16*(index/16)))).size := by simp only [Array.size_range]; omega",
          "  have row := Array.all_eq_true.mp checked (index%16) offsetBound",
          "  rw [Array.getElem_range] at row",
          "  have same : 16*(index/16)+index%16 = index := by omega",
          "  simpa only [same] using row", "", "#print axioms checked", "end SClean.BorrowedReadComplete", ""]
(OUT / "BorrowedReadComplete.lean").write_text("\n".join(lines))
print("Borrowed-read kernel chunks: 57; blocks: 901")
