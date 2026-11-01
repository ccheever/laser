import Layout.Dscan.Relation

/-! [inferred] Pool tags arise only from ADR while no pool tag is live.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the supplied history typing rather than a static join approximation.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def NoPools (env : Layout.AddressUse.Env) : Prop := ∀ r, env r ≠ .pool

def OnlyPool1 (env : Layout.AddressUse.Env) : Prop := ∀ r, env r = .pool ↔ r.val = 1

theorem noPools_tag (env : Layout.AddressUse.Env) (no : NoPools env) (rn : Reg) : tag env rn ≠ .pool := by
  unfold tag
  split
  · exact no _
  · decide

theorem noPools_set (env : Layout.AddressUse.Env) (no : NoPools env) (rd : Reg) (kind : Kind) (different : kind ≠ .pool) :
    NoPools (AddressUse.set env rd kind) := by
  intro r
  by_cases same : r.val = rd.toNat
  · simpa only [AddressUse.set,ite_eq_left same] using different
  · simpa only [AddressUse.set,ite_eq_right same] using no r

theorem noPools_pure (env : Layout.AddressUse.Env) (i : Instr) (no : NoPools env) : NoPools (afterPure env i) := by
  unfold afterPure
  split
  · exact noPools_set env no _ .data (by decide)
  · exact no

theorem noPools_after (env : Layout.AddressUse.Env) (i : Instr) (no : NoPools env)
    (notAdr : ∀ page rd off, i ≠ .adr page rd off) : NoPools (siteAfter env i) := by
  cases classified : site env i with
  | indexed rule =>
    simp only [siteAfter,classified]
    cases rule <;> simp only [afterIndexed]
    all_goals repeat' first | contradiction | exact no | exact noPools_pure env _ no | exact noPools_set env no _ .data (by decide) | split
  | normal rule =>
    simp only [siteAfter,classified]
    cases rule
    case pure => exact noPools_pure env i no
    case poolAdr =>
      cases i <;> try exact no
      case adr page rd off => exact False.elim (notAdr page rd off rfl)
    case poolAdd =>
      cases i <;> try exact no
      case addSub width sub flags rd rn operand =>
        have tagFalse : (tag env rn == .pool) = false :=
          Bool.eq_false_iff.mpr (by intro yes; exact noPools_tag env no rn (beq_iff_eq.mp yes))
        simp [site,tagFalse] at classified
    all_goals simp only [afterRule]
    all_goals repeat' first | contradiction | exact no | exact noPools_pure env _ no | exact noPools_set env no _ .data (by decide) |
      exact noPools_set env no _ .link (by decide) | split

theorem noPools_to_one (env : Layout.AddressUse.Env) (no : NoPools env) : OnlyPool1 (AddressUse.set env 1 .pool) := by
  intro r
  by_cases same : r.val = 1
  · simp [AddressUse.set,same]
  · simp [AddressUse.set,same,no r]

theorem onlyPool1_read (env : Layout.AddressUse.Env) (only : OnlyPool1 env) : tag env 1 = .pool := by
  exact (only ⟨1,by decide⟩).mpr rfl

theorem onlyPool1_set_other (env : Layout.AddressUse.Env) (only : OnlyPool1 env) (rd : Reg)
    (different : rd.toNat ≠ 1) : OnlyPool1 (AddressUse.set env rd .data) := by
  intro r
  by_cases same : r.val = rd.toNat
  · have other : r.val ≠ 1 := same ▸ different
    simp [AddressUse.set,same,different]
  · simpa only [AddressUse.set,ite_eq_right same] using only r

theorem onlyPool1_clear (env : Layout.AddressUse.Env) (only : OnlyPool1 env) : NoPools (AddressUse.set env 1 .data) := by
  intro r
  by_cases same : r.val = 1
  · simp [AddressUse.set,same]
  · simpa [AddressUse.set,same] using (not_congr (only r)).mpr same

end Layout.Dscan.SlicePR
