import SDscan.Split.InlineIdent.ScalarHelper.Initial
import SDscan.Split.InlineIdent.Helper.Sentinel

/-! [inferred] The actual scalar inline segment and the NEON replacement reach the same cursor.
The surrounding replay must supply the paired target state and its live-memory relation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — do not confuse a closed local replacement with the universal transfer row.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure HelperPair (a : EntryInput) (base : Addr) (source target : FragmentV1Machine.State)
    (start limit : Nat) (remaining : List Instr) where
  finish : Nat
  sourcePath : ScalarLoopWitness base source finish
  targetPath : Helper.ScanWitness a base target start limit
  sameResult : targetPath.result = finish
  tail : List Instr
  sourceSplit : remaining = sourcePath.indices.map scalarGet++tail
  sourceSafe : Word.Safe (sourcePath.indices.map scalarGet) source

theorem helper_pair (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+7328)
    (target : FragmentV1Machine.State) (targetPC : target.machine.pc = old.a.imageBase+7328)
    (cursor : target.machine.x 11 = (Word.execute head old.target).machine.x 11)
    (limit : target.machine.x 10 = (Word.execute head old.target).machine.x 10)
    (ordered : ((Word.execute head old.target).machine.x 11).toNat ≤ ((Word.execute head old.target).machine.x 10).toNat)
    (descriptor : target.machine.mem.readLE (target.machine.x 6+0x20e8) 8 = old.a.source)
    (home : AccessAllowed target ⟨true,target.machine.x 6+0x20e8,8⟩)
    (readable : SourceReadable old.a target)
    (bytes : ∀ offset, offset < old.a.n+64 → target.machine.mem (old.a.source+BitVec.ofNat 64 offset) =
      (Word.execute head old.target).machine.mem (old.a.source+BitVec.ofNat 64 offset))
    (padding : ∀ i, i < 64 → ScanSpec.byteAt target.machine.mem old.a.source (old.a.n+i) = 10) :
    Nonempty (HelperPair old.a old.a.imageBase (Word.execute head old.target) target
      ((Word.execute head old.target).machine.x 11).toNat ((Word.execute head old.target).machine.x 10).toNat (instruction::tail)) := by
  let source := Word.execute head old.target
  let start := (source.machine.x 11).toNat
  let bound := (source.machine.x 10).toNat
  have context := scalar_context_initial old head tail instruction split sourcePC
  have orderedN : start ≤ bound := ordered
  have limitN : bound ≤ old.a.n+1 := context.limitN
  obtain ⟨scalar⟩ := scalar_scan old.a old.a.imageBase source start bound context ordered sourcePC
  have cursorWord : target.machine.x 11 = BitVec.ofNat 64 start := by
    rw [cursor]
    simp only [start,source,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have limitWord : target.machine.x 10 = BitVec.ofNat 64 bound := by
    rw [limit]
    simp only [bound,source,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  obtain ⟨neon⟩ := Helper.scan_padding old.a old.a.imageBase target start bound ordered
    (by omega) (source.machine.x 10).isLt context.small cursorWord limitWord
    descriptor home readable padding targetPC
  have keepEq (index : Nat) (inside : index < bound) :
      ScanSpec.identKeep target.machine.mem old.a.source index = ScanSpec.identKeep source.machine.mem old.a.source index := by
    have limitN : bound ≤ old.a.n+1 := context.limitN
    unfold ScanSpec.identKeep ScanSpec.byteAt
    rw [bytes index (by omega),bytes (index+1) (by omega)]
  have targetLeast : ScanSpec.LeastBoundary (ScanSpec.identKeep source.machine.mem old.a.source) start bound neon.result := by
    refine ⟨neon.least.1,neon.least.2.1,?_,?_⟩
    · intro index lower upper
      rw [←keepEq index (by have := neon.least.2.1; omega)]
      exact neon.least.2.2.1 index lower upper
    · intro inside
      rw [←keepEq neon.result inside]
      exact neon.least.2.2.2 inside
  have same := least_unique (ScanSpec.identKeep source.machine.mem old.a.source) start bound neon.result scalar.finish
    targetLeast scalar.least
  obtain ⟨remaining,sourceSplit,sourceSafe⟩ := scalar_actual_segment old head (instruction::tail) split
    scalar.path.indices scalar.path.checked scalar.path.follows
  exact ⟨⟨scalar.finish,scalar.path,neon,same,remaining,sourceSplit,sourceSafe⟩⟩

#print axioms helper_pair
end SDscan.Split.InlineIdent.ScalarHelper
