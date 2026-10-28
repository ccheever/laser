import SClean.BorrowedReadCheck

namespace SClean.BorrowedReadFacts01
-- @ref LLP 0002.003#34-producers — kernel-check borrowed-read prefixes on the actual literal images.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk16 : BorrowedReadCheck.chunk 16 = true := by decide +kernel

theorem chunk17 : BorrowedReadCheck.chunk 17 = true := by decide +kernel

theorem chunk18 : BorrowedReadCheck.chunk 18 = true := by decide +kernel

theorem chunk19 : BorrowedReadCheck.chunk 19 = true := by decide +kernel

theorem chunk20 : BorrowedReadCheck.chunk 20 = true := by decide +kernel

theorem chunk21 : BorrowedReadCheck.chunk 21 = true := by decide +kernel

theorem chunk22 : BorrowedReadCheck.chunk 22 = true := by decide +kernel

theorem chunk23 : BorrowedReadCheck.chunk 23 = true := by decide +kernel

theorem chunk24 : BorrowedReadCheck.chunk 24 = true := by decide +kernel

theorem chunk25 : BorrowedReadCheck.chunk 25 = true := by decide +kernel

theorem chunk26 : BorrowedReadCheck.chunk 26 = true := by decide +kernel

theorem chunk27 : BorrowedReadCheck.chunk 27 = true := by decide +kernel

theorem chunk28 : BorrowedReadCheck.chunk 28 = true := by decide +kernel

theorem chunk29 : BorrowedReadCheck.chunk 29 = true := by decide +kernel

theorem chunk30 : BorrowedReadCheck.chunk 30 = true := by decide +kernel

theorem chunk31 : BorrowedReadCheck.chunk 31 = true := by decide +kernel

end SClean.BorrowedReadFacts01
