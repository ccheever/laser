import SClean.BorrowedReadCheck

namespace SClean.BorrowedReadFacts03
-- @ref LLP 0002.003#34-producers — kernel-check borrowed-read prefixes on the actual literal images.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk48 : BorrowedReadCheck.chunk 48 = true := by decide +kernel

theorem chunk49 : BorrowedReadCheck.chunk 49 = true := by decide +kernel

theorem chunk50 : BorrowedReadCheck.chunk 50 = true := by decide +kernel

theorem chunk51 : BorrowedReadCheck.chunk 51 = true := by decide +kernel

theorem chunk52 : BorrowedReadCheck.chunk 52 = true := by decide +kernel

theorem chunk53 : BorrowedReadCheck.chunk 53 = true := by decide +kernel

theorem chunk54 : BorrowedReadCheck.chunk 54 = true := by decide +kernel

theorem chunk55 : BorrowedReadCheck.chunk 55 = true := by decide +kernel

theorem chunk56 : BorrowedReadCheck.chunk 56 = true := by decide +kernel

end SClean.BorrowedReadFacts03
