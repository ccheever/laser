-- @ref LLP 0049.012.006#observations — a proof-only experiment.
namespace Laser.Machine.Caller.Ibex.Observation
set_option maxRecDepth 8192

private theorem zero_nat {n : Nat} (x : BitVec n) : x = 0#n ↔ x.toNat = 0 := by
  constructor
  · intro h; rw [h]; rfl
  · intro h; exact BitVec.eq_of_toNat_eq h

theorem larger_zero (a b : Byte) : larger a b = 0#8 ↔ a = 0#8 ∧ b = 0#8 := by
  simp only [larger, BitVec.lt_def, zero_nat]
  split <;> omega

theorem peak_zero (x : Word) : peak x 8 = 0#8 ↔ x = 0#64 := by
  have lanes (n : Nat) (h : peak x n = 0#8) : ∀ i < n, lane x i = 0#8 := by
    induction n with
    | zero => intro i hi; omega
    | succ n ih =>
      rw [peak, larger_zero] at h
      intro i hi
      by_cases e : i = n
      · exact e.symm ▸ h.2
      · exact ih h.1 i (by omega)
  constructor
  · intro h
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    have bit := congrArg (fun b : Byte => b.getLsbD (i%8)) (lanes 8 h (i/8) (by omega))
    simp only [lane, BitVec.getLsbD_extractLsb',
      show 8*(i/8)+i%8 = i by omega] at bit
    simpa [show i%8 < 8 by omega] using bit
  · intro h; subst x; rfl

theorem widen_zero (x : Byte) : x.setWidth 64 = 0#64 ↔ x = 0#8 := by
  rw [zero_nat, zero_nat, BitVec.toNat_setWidth_of_le (by decide)]

-- ldp q0,q1,[x0] / orr v2.16b,v0.16b,v1.16b / umaxv b2,v2.16b / umov w0,v2.b[0]
def candidate : Program := { Live.block0.program with
  xWrites := 1
  code := [0xad400400, 0x4ea11c02, 0x6e30a842, 0x0e013c40] }

private def maximum : Value :=
  .maximum (.alu .bor (.input 0) (.input 2)) (.alu .bor (.input 1) (.input 3))

private def joined : Value :=
  .binary .bor (.binary .bor (.input 0) (.input 1)) (.binary .bor (.input 2) (.input 3))

private theorem decode : machine candidate = some [maximum] := by rfl
private theorem source : portable Live.block0.program = some [joined] := by rfl

-- Replacing the helper itself would be wrong. Every word here is 256.
example : eval (fun _ => 256) maximum = 1 ∧ eval (fun _ => 256) joined = 256 :=
  ⟨rfl,rfl⟩

theorem observes (w : Nat → Word) : eval w maximum = 0#64 ↔ eval w joined = 0#64 := by
  simp only [maximum, joined, eval, Op.apply, widen_zero, larger_zero, peak_zero, BitVec.or_eq_zero_iff]
  exact ⟨fun ⟨⟨a,c⟩,b,d⟩ => ⟨⟨a,b⟩,c,d⟩, fun ⟨⟨a,b⟩,c,d⟩ => ⟨⟨a,c⟩,b,d⟩⟩

-- The live caller graph uses just one machine block.
def alternative : Dispatch := applyBlock (fun _ => machine candidate)

theorem empty_eq : Live.fn0_1 alternative = Live.fn0_1 (applyBlock portable) := by
  funext f xs
  unfold Live.fn0_1 Live.fn0_0 alternative applyBlock
  rw [decode, source]
  cases marshal Live.block0.program.layout [.view xs] <;> simp [observes]

theorem cleared : Live.entry0 alternative = Live.entry0 (applyBlock machine) := by
  rw [Live.entry0_equivalent]
  unfold Live.entry0 Live.fn1_0
  rw [empty_eq]

theorem decisions {α : Type} (before : List Word) (r : Row) (after : List Word)
    (frame handlers : Bool) (observe : Decisions → α) (fuel : Nat) :
    (Live.entry0 alternative fuel (borrow before r after)).map
        (fun v => observe (changed (v != 0) frame handlers)) =
      some (observe (original r frame handlers)) := by
  rw [cleared]
  exact (emit_branch before r after frame handlers observe fuel).1

theorem counted : Live.entry1 alternative = Live.entry1 (applyBlock machine) := by
  rw [Live.entry1_equivalent]
  have same : Live.fn1_0 alternative = Live.fn1_0 (applyBlock portable) :=
    cleared.trans Live.entry0_equivalent
  unfold Live.entry1 Live.fn1_1 Live.fn1_1_turn0
  rw [same]

theorem correct (rs : List Row) (small : 4 * rs.length < 2^32)
    (f : Nat) (enough : rs.length < f) :
    (Live.entry1 alternative f (rows rs)).map BitVec.toNat = some (rs.filter empty).length := by
  rw [counted]
  exact tally rs small f enough

#print axioms decisions
#print axioms counted
#print axioms cleared
#print axioms correct
end Laser.Machine.Caller.Ibex.Observation
