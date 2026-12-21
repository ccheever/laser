-- @ref LLP 0049.017.014#chunk-contracts
import O2.Save

-- Establish all exits of the same tests at different locations. The
-- branch distances come from the endpoints and must agree with decoding.
namespace ReaderISA
open O2.ISA Arm64
set_option maxHeartbeats 1800000

def distance (i j : Nat) := uv (j*4) - uv (i*4)

theorem distance_eq (i j : Nat) : uv (i*4) + distance i j = uv (j*4) := by
  rw [distance,BitVec.add_comm,BitVec.sub_add_cancel]

structure Tests (w : List I) (i reject : Nat) : Prop where
  zero : CorrectAt w i (.cbz .W64 false (.gpr 2) (distance i reject))
  same : CorrectAt w (i+1) (.addSubShift .W64 .SUBS .xzr (.gpr 2) (.gpr 3) .LSL 0)
  ne : CorrectAt w (i+2) (.bCond .NE (distance (i+2) reject))
  limit : CorrectAt w (i+3) (.addSubShift .W32 .SUBS .xzr (.gpr 4) (.gpr 1) .LSL 0)
  hs : CorrectAt w (i+4) (.bCond .CS (distance (i+4) reject))

def tags (s : K) : K :=
  { s with flags := (AddWithCarry64 (s.x 2) (~~~(s.x 3)) true).2 }
def indices (s : K) := s.compare (s.w 4) (s.w 1)

theorem tagsZ (s : K) : (tags s).flags.z = decide (s.x 2 = s.x 3) := by
  change ((AddWithCarry64 (s.x 2) (~~~(s.x 3)) true).1 == 0#64) = _
  rw [sub64]
  apply Bool.eq_iff_iff.mpr
  rw [beq_iff_eq,decide_eq_true_iff]
  constructor
  · intro eq
    have e := BitVec.sub_add_cancel (s.x 2) (s.x 3)
    rw [eq,BitVec.zero_add] at e
    exact e.symm
  intro eq
  rw [eq,BitVec.sub_self]

def pass (s : K) := s.x 2 ≠ 0 ∧ s.x 2 = s.x 3 ∧ (s.w 4).toNat < (s.w 1).toNat
instance (s : K) : Decidable (pass s) := by unfold pass; infer_instance

def tested (s : K) : K :=
  {s with flags := if s.x 2 = 0 then s.flags
    else if s.x 2 = s.x 3 then (indices s).flags else (tags s).flags}

variable {w : List I} {i j : Nat}

theorem check (g : Tests w i j) (s : K) :
    Leg w i s (some (if pass s then i+5 else j)) (tested s) := by
  have z := branch (s := s) _ (s.x 2 == 0) g.zero (distance_eq i j) (fun _ _ => rfl)
  have cmp : Leg w (i+1) s (some (i+2)) (tags s) := by
    apply along g.same
    intro q pc
    change K.place {s with flags := (AddWithCarry64 (s.x 2) (~~~(s.x 3 <<< 0)) true).2}
      q (pc+4) = _
    rw [BitVec.shiftLeft_zero]
    rfl
  have ne := branch (s := tags s) _ (!(tags s).flags.z) g.ne (distance_eq (i+2) j)
    (fun _ _ => rfl)
  have lim : Leg w (i+3) (tags s) (some (i+4)) (indices s) := by
    apply along g.limit
    refine flags (diff (low (narrow (s.x 4))) (low (widen (low (narrow (s.x 1)) <<< 0))))
      (fun _ _ => rfl) ?_
    simp only [narrow,lowWiden,BitVec.shiftLeft_zero]
    rfl
  have hs := branch (s := indices s) _ (indices s).flags.c g.hs (distance_eq (i+4) j)
    (fun _ _ => rfl)
  by_cases empty : s.x 2 = 0
  · rw [ite_eq_right (fun ok => ok.1 empty),tested,ite_eq_left empty]
    rw [ite_eq_left (beq_iff_eq.mpr empty)] at z
    exact z
  rw [ite_eq_right (fun eq => empty (beq_iff_eq.mp eq))] at z
  rw [tested,ite_eq_right empty]
  rw [tagsZ] at ne
  by_cases equal : s.x 2 = s.x 3
  · rw [ite_eq_left equal]
    simp only [decide_eq_true equal,Bool.not_true,Bool.false_eq_true,ite_false] at ne
    have c : (indices s).flags.c = decide ((s.w 1).toNat ≤ (s.w 4).toNat) := diffC _ _
    rw [c] at hs
    by_cases ok : (s.w 4).toNat < (s.w 1).toNat
    · rw [ite_eq_left ⟨empty,equal,ok⟩]
      rw [ite_eq_right (fun h => Nat.not_le.mpr ok (of_decide_eq_true h))] at hs
      exact z.next (cmp.next (ne.next (lim.next hs)))
    rw [ite_eq_right (fun h => ok h.2.2)]
    rw [ite_eq_left (decide_eq_true (Nat.le_of_not_lt ok))] at hs
    exact z.next (cmp.next (ne.next (lim.next hs)))
  rw [ite_eq_right equal,ite_eq_right (fun h => equal h.2.1)]
  simp only [decide_eq_false equal,Bool.not_false,ite_true] at ne
  exact z.next (cmp.next ne)

end ReaderISA
