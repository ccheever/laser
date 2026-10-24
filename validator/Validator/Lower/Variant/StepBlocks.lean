import Validator.Lower.Variant.LayerAccess
import Validator.Lower.Variant.LayerExtra
import Validator.Lower.Variant.StepContract
import Validator.Lower.Refinement

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] relocated literal initialization.
namespace Validator.Lower.Variant
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
open Showcase.IdentStep (i)
open Showcase.IdentStep2

theorem constants_simulate (base : Addr) (s : Arm64.State)
    (hpc : s.pc = base)
    (hl : s.mem.readLE (base+604) 16 = lowTable)
    (hh : s.mem.readLE (base+620) 16 = highTable) (f : Nat) :
    Showcase.exec f constants (view s) = some (view (execList Image.constantsPath s)) := by
  generalize hsu : Arm64.exec (.literal true 8 604) s = u
  generalize huv : Arm64.exec (.literal true 9 616) u = v
  have hu : view u = (view s).setV 8 lowTable := by
    rw [← hsu]
    exact vconst_correct_at 8 lowTable 604 s (by simpa [hpc] using hl)
  have hv : view v = (view u).setV 9 highTable := by
    rw [← huv]
    apply vconst_correct_at 9 highTable 616 u
    simpa [← hsu,Arm64.execLiteral,Arm64.State.writeV,hpc,BitVec.add_assoc] using hh
  have ht : view (execList (code Image.tailConstants) v) = eval Image.tailConstants (view v) :=
    trace_semantics Image.tailConstants (by decide) v
  have hp : execList Image.constantsPath s = execList (code Image.tailConstants) v := by
    rw [Image.constantsPath,execList_append]
    change execList (code Image.tailConstants) (Arm64.exec (.literal true 9 616)
      (Arm64.exec (.literal true 8 604) s)) = _
    rw [hsu,huv]
  rw [hp,ht,hv,hu]
  simp [constants,Image.tailConstants,Showcase.block,i,eval]
  rfl

theorem constants_pc (s : Arm64.State) :
    (execList Image.constantsPath s).pc = s.pc+32 := by
  exact (extraPlainList_effect Image.constantsPath (by decide) s).2

theorem literal_span (base : Addr) (hn : (imageRegion base).NoWrap)
    (off : Nat) (h : off+16 ≤ 32) :
    Span (literalRegion base) (base+604+BitVec.ofNat 64 off) 16 := by
  change base.toNat + 4*Image.words.length < 2^64 at hn
  have sizes := Image.sizes
  have hb : (base+604).toNat = base.toNat+604 := add_toNat base 604 (by omega)
  intro k hk
  change (base+604).toNat ≤ (base+604+BitVec.ofNat 64 off+BitVec.ofNat 64 k).toNat ∧
    (base+604+BitVec.ofNat 64 off+BitVec.ofNat 64 k).toNat < (base+604).toNat+32
  rw [BitVec.add_assoc,← BitVec.ofNat_add,add_toNat (base+604) (off+k) (by omega),hb]
  omega

theorem constants_safe (a : Showcase.Spec.Args) (base : Addr) (s : Arm64.State)
    (hpc : s.pc = base) (hn : (imageRegion base).NoWrap) :
    SafePathWith a (literalRegion base) Image.constantsPath s := by
  rw [Image.constantsPath,safeWith_append]
  constructor
  · refine ⟨?_,?_,trivial⟩
    · intro e he k hk
      simp only [accesses,List.mem_singleton] at he
      subst e
      apply Or.inr
      simpa [hpc] using literal_span base hn 0 (by decide) k hk
    · intro e he k hk
      simp only [accesses,List.mem_singleton] at he
      subst e
      apply Or.inr
      simpa [hpc,BitVec.add_assoc] using literal_span base hn 16 (by decide) k hk
  · exact trace_safeWith a (literalRegion base) Image.tailConstants (by decide) _ (by
      simp [Image.tailConstants,Showcase.block,i,Footprints,Footprint])

#print axioms constants_simulate
end Validator.Lower.Variant
