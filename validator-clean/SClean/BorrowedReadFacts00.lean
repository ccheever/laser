import SClean.BorrowedReadCheck

namespace SClean.BorrowedReadFacts00
-- @ref LLP 0002.003#34-producers — kernel-check borrowed-read prefixes on the actual literal images.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk00 : BorrowedReadCheck.chunk 0 = true := by decide +kernel

theorem chunk01 : BorrowedReadCheck.chunk 1 = true := by decide +kernel

theorem chunk02 : BorrowedReadCheck.chunk 2 = true := by decide +kernel

theorem chunk03 : BorrowedReadCheck.chunk 3 = true := by decide +kernel

theorem chunk04 : BorrowedReadCheck.chunk 4 = true := by decide +kernel

theorem chunk05 : BorrowedReadCheck.chunk 5 = true := by decide +kernel

theorem chunk06 : BorrowedReadCheck.chunk 6 = true := by decide +kernel

theorem chunk07 : BorrowedReadCheck.chunk 7 = true := by decide +kernel

theorem chunk08 : BorrowedReadCheck.chunk 8 = true := by decide +kernel

theorem chunk09 : BorrowedReadCheck.chunk 9 = true := by decide +kernel

theorem chunk10 : BorrowedReadCheck.chunk 10 = true := by decide +kernel

theorem chunk11 : BorrowedReadCheck.chunk 11 = true := by decide +kernel

theorem chunk12 : BorrowedReadCheck.chunk 12 = true := by decide +kernel

theorem chunk13 : BorrowedReadCheck.chunk 13 = true := by decide +kernel

theorem chunk14 : BorrowedReadCheck.chunk 14 = true := by decide +kernel

theorem chunk15 : BorrowedReadCheck.chunk 15 = true := by decide +kernel

end SClean.BorrowedReadFacts00
