import SDscan.Split.Quote.Classify
import SDscan.Split.Quote.Read

/-! [inferred] The classifier has exactly one data event: its unaligned Q
load. Vector arithmetic creates no additional accesses or initialized bytes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove actual path safety from the widened read permission.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem classify_safe (state : FragmentV1Machine.State)
    (permission : AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,16⟩) :
    Word.Safe classify state := by
  rw [classify_eq]
  simp +instances [Word.Safe,Lower.accesses,Word.exec,FragmentV1Machine.written,
    Arm64.Conformance.stores,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.execAdd,Lower.add_value,Arm64.operand,Arm64.shift,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits]
  exact permission

 theorem classify_safe_prefix (run : Run 2) (head : List Arm64.Instr)
    (source : (Word.execute head run.target).machine.x 1 = run.a.source)
    (cursor : ((Word.execute head run.target).machine.x 11).toNat ≤ run.a.n) :
    Word.Safe classify (Word.execute head run.target) :=
  classify_safe _ (quote_qread run head source cursor)

#print axioms classify_safe_prefix
end SDscan.Split.Quote
