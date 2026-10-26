import S4Shape.V2.ScanJoint.DecimalNumber
import S4Shape.V2.ScanJoint.Slash
import Validator.Showcase.LexerCore.ScanDecimal.Number

-- @ref LLP 0002.003#118-s4-the-route — retain cursor progress, NumberSlice admission and protected coordinates in the one numeric replay.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Sync BodyPoint LoadedPoint)
open ScanProgress.Decimal
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure NumberPoint (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r) where
  frozen : Config
  variant : Config
  next : Nat
  exponent : Bool
  path : PairedPath o {entry.frozen with todo := .stmt ScanDecimal.arm :: entry.frozen.todo}
    {entry.variant with todo := .stmt arm :: entry.variant.todo} frozen variant
  replay : NumberReplayResult o entry.frozen entry.variant b.cursor frozen variant
  frozenRead : Hoare.CoreRules.ReadEffect numberKeep entry.frozen.frame entry.frozen.state frozen.state
  variantRead : Hoare.CoreRules.ReadEffect numberKeep entry.variant.frame entry.variant.state variant.state
  invariant : ScanInvariant o.af frozen o.initial b.current o.start o.finish next o.available
  frozenKnown : Inputs frozen (ScanDecimal.tokenEnv b.cursor next o.finish o.initial.base)
  variantKnown : Inputs variant (ScanDecimal.tokenEnv b.cursor next o.finish o.initial.base)
  frozenExponent : Inputs frozen [("exponent@2293",.bool exponent)]
  variantExponent : Inputs variant [("exponent@2293",.bool exponent)]
  advance : b.cursor < next
  bound : next ≤ o.finish
  number : exponent = true → NumberSlice o.af frozen.state.mem b.cursor next

theorem number_point (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r)
    (selected : ScanProgress.Decimal (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1))) : Nonempty (NumberPoint o b r entry) := by
  have beginF : Inputs entry.frozen [("begin@1610",u64 b.cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact entry.frozenReads _ (by simp [Identifier.carry])
  have beginV : Inputs entry.variant [("begin@1610",u64 b.cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact entry.variantReads _ (by simp [Identifier.carry])
  obtain ⟨f,v,replay,readF,readV,path⟩ := number_pair entry.sync beginF beginV
  let next := numericEnd o.af entry.frozen.state.mem b.cursor o.finish
  let flag := numericExponent o.af entry.frozen.state.mem b.cursor o.finish
  have digit : digitByte (byteAt o.af entry.frozen.state.mem b.cursor) = true := by
    have bound : b.cursor < o.af.n+64 := by have := b.inside; have := b.sync.finish_bound; omega
    have bytes := (Identifier.checkpoint_source entry.sync b.cursor bound).trans
      (Identifier.checkpoint_source b.sync b.cursor bound).symm
    change digitByte (entry.frozen.state.mem _).toNat = true
    rw [bytes]
    exact selected.2.2
  have whole := ScanDecimal.endpoint_spec o.af entry.frozen.state.mem b.cursor o.finish entry.sync.cursor_bound
  have progress := ScanDecimal.endpoint_progress o.af entry.frozen.state.mem b.cursor o.finish b.inside digit
  have fraction := ScanDecimal.fraction_bounds o.af entry.frozen.state.mem _ o.finish whole.2.1
  have number := ScanDecimal.number_bounds o.af entry.frozen.state.mem
    (numericMarker o.af entry.frozen.state.mem b.cursor o.finish) o.finish fraction.2
  have advance : b.cursor < next := by
    dsimp [next,numericEnd,numericMarker] at *
    omega
  have upper : next ≤ o.finish := number.2
  have cursorRead : f.frame.read f.state "i@1393" = .ok (u64 next) :=
    replay.frozenReads ("i@1393",u64 next) (by simp [numberValues,next])
  have invariant := ScanDecimal.invariant_after_read entry.sync.frozenInv replay.frozenEffect.1 readF
    (fun name member => List.mem_append_left _ member) (Nat.le_of_lt advance) upper cursorRead
  have knownF : Inputs f (ScanDecimal.tokenEnv b.cursor next o.finish o.initial.base) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact replay.frozenReads nv (by simpa only [ScanDecimal.numberEnv,numberValues,next,flag,List.cons_append,List.nil_append] using List.mem_append_left [("exponent@2293",.bool flag)] member)
    · rcases List.mem_singleton.mp member with rfl
      have base := ScanDecimal.invariant_bounds entry.sync.frozenInv
      change f.frame.read f.state "bad_col@1360" = _
      rw [replay.frozenEffect.1]
      have keeps : entry.frozen.frame.read f.state "bad_col@1360" = entry.frozen.frame.read entry.frozen.state "bad_col@1360" :=
        readF.1.2.2.2.2.2 "bad_col@1360" (by simp [numberKeep,Scan.scanReadonly])
      rw [keeps]
      simpa only [base.2.2.2.2] using entry.frozenReads ("bad_col@1360",u32 (b.cursor-b.current.base+1)) (by simp [Identifier.carry])
  have knownV : Inputs v (ScanDecimal.tokenEnv b.cursor next o.finish o.initial.base) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact replay.variantReads nv (by simpa only [ScanDecimal.numberEnv,numberValues,next,flag,List.cons_append,List.nil_append] using List.mem_append_left [("exponent@2293",.bool flag)] member)
    · rcases List.mem_singleton.mp member with rfl
      have base := ScanDecimal.invariant_bounds entry.sync.frozenInv
      change v.frame.read v.state "bad_col@1360" = _
      rw [replay.variantEffect.1]
      have keeps : entry.variant.frame.read v.state "bad_col@1360" = entry.variant.frame.read entry.variant.state "bad_col@1360" :=
        readV.1.2.2.2.2.2 "bad_col@1360" (by simp [numberKeep,Scan.scanReadonly])
      rw [keeps]
      simpa only [base.2.2.2.2] using entry.variantReads ("bad_col@1360",u32 (b.cursor-b.current.base+1)) (by simp [Identifier.carry])
  refine ⟨⟨f,v,next,flag,path,replay,readF,readV,invariant,knownF,knownV,
    (fun nv member => replay.frozenReads nv (by simpa only [numberValues,flag,next,List.cons_append,List.nil_append] using List.mem_append_right [("i@1393",u64 next),("begin@1610",u64 b.cursor),("end@1289",u64 o.finish)] member)),
    (fun nv member => replay.variantReads nv (by simpa only [numberValues,flag,next,List.cons_append,List.nil_append] using List.mem_append_right [("i@1393",u64 next),("begin@1610",u64 b.cursor),("end@1289",u64 o.finish)] member)),
    advance,upper,?_⟩⟩
  intro accepted
  rw [readF.1.2.1]
  exact ScanDecimal.scanned_number_slice o.af entry.frozen.state.mem b.cursor o.finish b.inside
    entry.sync.finish_bound digit accepted

#print axioms number_point
end S4Shape.V2.ScanJoint.Decimal
