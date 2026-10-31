import SDscan.Split.InlineIdent.Origins.Core

/-! [inferred] Lookup equations for the register-forgetting part of origin transfer.
-- @ref LLP 0002.003#34-producers — retaining a fact requires an unchanged hardware register.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

def originKillRegisters (keys : List Nat) (gp : Array OriginFact) : Array OriginFact :=
  keys.foldl (fun gp key => if key < 31 then gp.set! key originUnknown else gp) gp

theorem origin_kill_size (keys : List Nat) (gp : Array OriginFact) :
    (originKillRegisters keys gp).size = gp.size := by
  induction keys generalizing gp with
  | nil => rfl
  | cons key rest ih =>
    simp only [originKillRegisters,List.foldl_cons]
    rw [←originKillRegisters,ih]
    split <;> simp [Array.size_set!]

theorem origin_kill_lookup (keys : List Nat) (gp : Array OriginFact) (size : gp.size = 31) (r : Fin 31) :
    ((originKillRegisters keys gp)[r.val]?.getD {}) =
      if r.val ∈ keys then originUnknown else gp[r.val]?.getD {} := by
  induction keys generalizing gp with
  | nil => simp [originKillRegisters]
  | cons key rest ih =>
    change ((originKillRegisters rest (if key < 31 then gp.set! key originUnknown else gp))[r.val]?.getD {}) = _
    rw [ih _ (by split <;> simp_all [Array.size_set!])]
    by_cases tail : r.val ∈ rest
    · simp [tail]
    · rw [if_neg tail]
      by_cases small : key < 31
      · rw [if_pos small]
        by_cases same : key = r.val
        · subst key
          rw [Array.set!_eq_setIfInBounds,Array.getElem?_setIfInBounds_self_of_lt (by rw [size]; exact r.isLt),Option.getD_some]
          simp
        · rw [Array.set!_eq_setIfInBounds,Array.getElem?_setIfInBounds_ne same]
          simp [List.mem_cons,tail,Ne.symm same]
      · rw [if_neg small]
        have different : r.val ≠ key := by have bound := r.isLt; omega
        simp [List.mem_cons,tail,different]

theorem origin_kill_holds (a : EntryInput) (host : Addr) (facts : OriginState) (source target : Arm64.State)
    (holds : OriginRegistersHold a host facts source) (keys : List Nat)
    (frame : ∀ r : Fin 31, r.val ∉ keys → target.x r = source.x r) :
    ∀ r : Fin 31, ((originKillRegisters keys facts.gp)[r.val]?.getD {}).Holds a host (target.x r) := by
  intro r
  rw [origin_kill_lookup keys facts.gp holds.1 r]
  split
  · exact origin_unknown_holds a host _
  · rename_i absent
    rw [frame r absent]
    exact holds.2 r

#print axioms origin_kill_holds
end SDscan.Split.InlineIdent
