import SDscan.Split.Quote.LiveFacts
import SDscan.Split.Quote.LiveWrites

/-! [inferred] PC-relative address construction has no memory read and uses
the common physical PC. Its result is therefore equal across the two images.
-- @ref LLP 0002.003#34-producers — preserve the unchanged constant-pool address producer.
-/
namespace SDscan.Split.Quote
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem adr_live (page : Bool) (d : Reg) (off : Addr) (before after : Nat)
    (s t : State) (same : RegisterAgree before s t)
    (carry : ∀ bit, bit < 7 → after.testBit bit = true →
      (Dead.gp d).testBit bit = false → before.testBit bit = true) :
    RegisterAgree after (Arm64.exec (.adr page d off) s) (Arm64.exec (.adr page d off) t) := by
  change RegisterAgree after
    {s.writeX d ((if page then s.pc &&& ~~~(4095#64) else s.pc)+off) with pc := s.pc+4}
    {t.writeX d ((if page then t.pc &&& ~~~(4095#64) else t.pc)+off) with pc := t.pc+4}
  have output := same.writeX d
    ((if page then s.pc &&& ~~~(4095#64) else s.pc)+off)
    ((if page then t.pc &&& ~~~(4095#64) else t.pc)+off) (by rw [same.pc]) carry
  exact output.withPC (s.pc+4) (t.pc+4) (congrArg (·+4) same.pc)

theorem adr_actual (i j : Nat) (bound : i < 4359) (next : j ∈ Dead.next i)
    (page : Bool) (d : Reg) (off : Addr) (actual : Dead.code i = .adr page d off)
    (s t : State) (same : RegisterAgree (Dead.live i) s t) :
    RegisterAgree (Dead.live j) (Arm64.exec (Dead.code i) s) (Arm64.exec (Dead.code i) t) := by
  rw [actual]
  apply adr_live page d off (Dead.live i) (Dead.live j) s t same
  intro bit hi wanted absent
  apply live_carried i j bound next bit hi wanted
  simpa only [actual,Dead.effects] using absent

#print axioms adr_actual
end SDscan.Split.Quote
