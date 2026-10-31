import SDscan.Split.InlineIdent.Origins.Computations

/-! [inferred] Selects preserve joined value facts and expose the CSINC zero predicate.
-- @ref LLP 0002.003#34-producers — the flag predicate is proved from actual scalar semantics.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_select_flags (s : Arm64.State) (operation : Arm64.Select) (d left right : Reg) (cond : BitVec 4) :
    (Arm64.exec (.select .x64 operation d left right cond) s).flags = s.flags := by
  change (s.write .x64 d _).flags = _
  exact origin_write_flags s d _ false

theorem origin_csel_value (s : Arm64.State) (d left right : Reg) (cond : BitVec 4) (bound : d.toNat < 31) :
    (Arm64.exec (.select .x64 .csel d left right cond) s).x ⟨d.toNat,bound⟩ =
      if Arm64.condition s.flags cond then s.readX left else s.readX right := by
  simp [Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX,bound]

theorem origin_csel_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (d left right : Reg) (cond : BitVec 4) :
    OriginCoreHolds a host (originTransfer index (.select .x64 .csel d left right cond) facts)
      (Arm64.exec (.select .x64 .csel d left right cond) s) := by
  let instruction := Instr.select .x64 .csel d left right cond
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  apply origin_write_computed a host _ _ current d _
  intro bound
  rw [origin_csel_value]
  split
  · exact origin_join_left a host _ _ _ (origin_gp_holds a host facts s holds.1 left)
  · exact origin_join_right a host _ _ _ (origin_gp_holds a host facts s holds.1 right)

theorem origin_csinc_value (s : Arm64.State) (d : Reg) (cond : BitVec 4) (bound : d.toNat < 31) :
    (Arm64.exec (.select .x64 .csinc d 31 31 cond) s).readX d =
      if Arm64.condition s.flags cond then 0 else 1 := by
  rw [SShape.Split.Values.Asm.select_zero_r]
  simp [Arm64.State.readX,Arm64.State.writeX,bound]

theorem origin_csinc_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (d : Reg) (cond : BitVec 4) (bound : d.toNat < 31) :
    OriginCoreHolds a host (originTransfer index (.select .x64 .csinc d 31 31 cond) facts)
      (Arm64.exec (.select .x64 .csinc d 31 31 cond) s) := by
  let instruction := Instr.select .x64 .csinc d 31 31 cond
  let t := Arm64.exec instruction s
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  have output : OriginFact.Holds a host {upper := some 1,nUpper := some 1} (t.readX d) := by
    rw [origin_csinc_value s d cond bound]
    cases Arm64.condition s.flags cond <;> simp [OriginFact.Holds] <;> omega
  have strengthened := origin_write_gp_core a host _ _ current d _ output
  refine ⟨strengthened.1,strengthened.2.1,?_,strengthened.2.2.2⟩
  intro r predicate found
  have same : (d,cond) = (r,predicate) := Option.some.inj found
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj same
  rw [origin_csinc_value s d cond bound,origin_select_flags]

#print axioms origin_csel_core
#print axioms origin_csinc_core
end SDscan.Split.InlineIdent
