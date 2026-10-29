import SClean.Split.Values.PairFacts
import SClean.ClassifiedOrigins
import SPromote.AdrBoundary

/-!
[inferred] Ordinary data instructions preserve separately described saved
return origins. Private copies must write outside the checked link domain.
-- @ref LLP 0002.003#34-producers — preserve link meanings without comparing relocated code addresses.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem ordinary_origins (origin : Nat → Addr) (frame : Addr) (facts : Links.Facts) (source : Arm64.State)
    (instruction : Instr) (values next : Nat → Term)
    (frameBase : source.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (checked : Symbolic.ordinary instruction values = some next) (form : Links.ordinary instruction = true)
    (pure : PureForms.check instruction = true)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds origin frame facts source) :
    LinksSound.Holds origin frame facts (Arm64.exec instruction source) := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    split at checked
    · rename_i allowed
      let register : Fin 31 := ⟨rt.toNat,allowed.2.2⟩
      let slot : Fin 3238 := ⟨offset.toNat/8,by have := allowed.2.1; omega⟩
      have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; have := allowed.1; omega
      have rtEq : rt = Recipe.reg register := SPromote.PrivateForm.register rt allowed.2.2
      have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by
        rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      have formParts : (rt.toNat != 30) = true ∧ Links.proposal.links.contains offset.toNat = false := by
        have actual : (rt.toNat != 30 && !Links.proposal.links.contains offset.toNat) = true := form
        simpa only [Bool.and_eq_true,Bool.not_eq_true'] using actual
      have ordinary : register.val ≠ 30 := bne_iff_ne.mp formParts.1
      have notLink : offset.toNat ∉ Links.proposal.links := by
        intro member
        have present := List.contains_iff_mem.mpr member
        rw [formParts.2] at present
        contradiction
      rw [rtEq,offsetEq]
      cases load with
      | true =>
        exact SPromote.PrivateOrigins.copy origin frame facts source (.load register slot) frameBase nowrap names
          (SPromote.PrivateOrigins.physical_unprotected register ordinary) holds
      | false =>
        have unprotected : SPromote.OriginShape.allowed (100000+8*slot.val) = false := by
          have absent : 8*slot.val ∉ SPromote.Context.links := by
            rw [←ClassifiedOrigins.link_offsets, numeric]
            exact notLink
          simp [SPromote.OriginShape.allowed,absent]
          omega
        exact SPromote.PrivateOrigins.copy origin frame facts source (.store register slot) frameBase nowrap names unprotected holds
    · contradiction
  · unfold Symbolic.executeScalar at checked
    cases compiled : Scalar.compile instruction values with
    | none => simp only [compiled] at checked; contradiction
    | some action => exact scalar_origins origin frame facts source instruction values action compiled pure names holds

theorem ordinary_after (facts : Links.Facts) (row : Demand.Row) (instruction : Instr)
    (values next : Nat → Term) (checked : Symbolic.ordinary instruction values = some next)
    (form : Links.ordinary instruction = true) (q : Nat) :
    Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    split at checked
    · rename_i allowed
      let register : Fin 31 := ⟨rt.toNat,allowed.2.2⟩
      have rtEq : rt = Recipe.reg register := SPromote.PrivateForm.register rt allowed.2.2
      have parts : (rt.toNat != 30) = true ∧ Links.proposal.links.contains offset.toNat = false := by
        have actual : (rt.toNat != 30 && !Links.proposal.links.contains offset.toNat) = true := form
        simpa only [Bool.and_eq_true,Bool.not_eq_true'] using actual
      rw [rtEq,LinksSound.after]
      exact SPromote.PrivateOrigins.ordinary_after facts (LinksSound.row row) load register offset (bne_iff_ne.mp parts.1) q
    · contradiction
  · unfold Symbolic.executeScalar at checked
    cases compiled : Scalar.compile instruction values with
    | none => simp only [compiled] at checked; contradiction
    | some action =>
      rw [LinksSound.after]
      exact SPromote.OriginMachine.pure_after facts (LinksSound.row row) instruction (scalar_supported instruction values action compiled) q

 theorem noncall_origins (origin : Nat → Addr) (frame : Addr) (facts : Links.Facts) (source : Arm64.State)
    (instruction : Instr) (control : ControlRows.NonCall instruction)
    (holds : LinksSound.Holds origin frame facts source) : LinksSound.Holds origin frame facts (Arm64.exec instruction source) := by
  cases control <;> exact holds

 theorem noncall_after (facts : Links.Facts) (row : Demand.Row) (instruction : Instr)
    (control : ControlRows.NonCall instruction) (q : Nat) :
    Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known := by
  cases control <;> rfl

 theorem adr_ordinary (rt : Fin 31) (offset : Addr) (checked : Links.ordinary (.adr false (Recipe.reg rt) offset) = true) : rt.val ≠ 30 := by
  intro same
  have registerEq : rt = (30 : Fin 31) := Fin.ext same
  subst rt
  cases checked

#print axioms ordinary_origins
end SClean.Split.Values
