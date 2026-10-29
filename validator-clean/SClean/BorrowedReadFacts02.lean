import SClean.BorrowedReadCheck

namespace SClean.BorrowedReadFacts02
-- @ref LLP 0002.003#34-producers — kernel-check borrowed-read prefixes on the actual literal images.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk32 : BorrowedReadCheck.chunk 32 = true := by decide +kernel

theorem chunk33 : BorrowedReadCheck.chunk 33 = true := by decide +kernel

theorem chunk34 : BorrowedReadCheck.chunk 34 = true := by decide +kernel

theorem chunk35 : BorrowedReadCheck.chunk 35 = true := by decide +kernel

theorem chunk36 : BorrowedReadCheck.chunk 36 = true := by decide +kernel

theorem chunk37 : BorrowedReadCheck.chunk 37 = true := by decide +kernel

theorem chunk38 : BorrowedReadCheck.chunk 38 = true := by decide +kernel

theorem chunk39 : BorrowedReadCheck.chunk 39 = true := by decide +kernel

theorem chunk40 : BorrowedReadCheck.chunk 40 = true := by decide +kernel

theorem chunk41 : BorrowedReadCheck.chunk 41 = true := by decide +kernel

theorem chunk42 : BorrowedReadCheck.chunk 42 = true := by decide +kernel

theorem chunk43 : BorrowedReadCheck.chunk 43 = true := by decide +kernel

theorem chunk44 : BorrowedReadCheck.chunk 44 = true := by decide +kernel

theorem chunk45 : BorrowedReadCheck.chunk 45 = true := by decide +kernel

theorem chunk46 : BorrowedReadCheck.chunk 46 = true := by decide +kernel

theorem chunk47 : BorrowedReadCheck.chunk 47 = true := by decide +kernel

end SClean.BorrowedReadFacts02
