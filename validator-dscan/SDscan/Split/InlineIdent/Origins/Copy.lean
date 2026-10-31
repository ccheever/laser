import SDscan.Split.InlineIdent.Origins.Computations

/-! [inferred] MOV copies exact values and creates sound alias classes.
-- @ref LLP 0002.003#34-producers — alias information follows actual register equality.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_write_gp_transfer (a : EntryInput) (host : Addr) (facts : OriginState) (source target : Arm64.State)
    (holds : OriginRegistersHold a host facts source) (r : Reg) (fact : OriginFact)
    (value : ∀ bound : r.toNat < 31, fact.Holds a host (target.x ⟨r.toNat,bound⟩))
    (frame : ∀ q : Fin 31, q.val ≠ r.toNat → target.x q = source.x q) :
    OriginRegistersHold a host (originWriteGP facts r fact) target := by
  unfold originWriteGP
  split
  · rename_i bound
    refine ⟨?_,?_⟩
    · simpa only [Array.size_set!,originDropAlias] using holds.1
    · intro q
      by_cases same : r.toNat = q.val
      · have within : r.toNat < facts.gp.size := by rw [holds.1]; exact bound
        simp only [Array.set!_eq_setIfInBounds]
        rw [same,Array.getElem?_setIfInBounds_self_of_lt (by rw [←same]; exact within),Option.getD_some]
        have eq : (⟨r.toNat,bound⟩ : Fin 31) = q := Fin.ext same
        exact eq ▸ value bound
      · simp only [Array.set!_eq_setIfInBounds,Array.getElem?_setIfInBounds_ne same]
        rw [frame q (Ne.symm same)]
        exact holds.2 q
  · rename_i outside
    refine ⟨holds.1,?_⟩
    intro q
    rw [frame q (by have top := q.isLt; omega)]
    exact holds.2 q

theorem origin_copy_related (facts : OriginState) (s : Arm64.State) (aliases : OriginAliasesHold facts s)
    (destination source : Fin 31) (different : source.val ≠ destination.val) :
    ∀ r ∈ ((originDropAlias facts destination.val).aliases.find? (fun group => group.contains source.val)).getD [source.val],
      r ≠ destination.val ∧ ∀ bound : r < 31, s.x ⟨r,bound⟩ = s.x source := by
  cases found : (originDropAlias facts destination.val).aliases.find? (fun group => group.contains source.val) with
  | none =>
    simp only [Option.getD_none,List.mem_singleton]
    intro r equal
    subst r
    exact ⟨different,fun _ => rfl⟩
  | some group =>
    simp only [Option.getD_some]
    have member := List.mem_of_find?_eq_some found
    have sourceMember : source.val ∈ group := List.contains_iff_mem.mp
      (@List.find?_some (List Nat) (fun group => group.contains source.val) group _ found)
    obtain ⟨original,present,inside⟩ := origin_drop_alias_member facts destination.val group member
    intro r member
    obtain ⟨rOld,rDifferent⟩ := inside r member
    exact ⟨rDifferent,fun bound => aliases original present r rOld source.val
      (inside source.val sourceMember).1 bound source.isLt⟩

theorem origin_copy_registers (a : EntryInput) (host : Addr) (facts : OriginState)
    (s t : Arm64.State) (holds : OriginRegistersHold a host facts s) (d source : Reg)
    (output : ∀ bound : d.toNat < 31, t.x ⟨d.toNat,bound⟩ = s.readX source)
    (frame : ∀ r : Fin 31, r.val ≠ d.toNat → t.x r = s.x r) :
    OriginRegistersHold a host (originCopyGP facts d source) t := by
  have registers := origin_write_gp_transfer a host facts s t holds d (originGP facts source)
    (fun bound => output bound ▸ origin_gp_holds a host facts s holds source) frame
  unfold originCopyGP
  split
  · split <;> exact registers
  · exact registers

theorem origin_drop_alias_transfer (facts : OriginState) (s t : Arm64.State)
    (aliases : OriginAliasesHold facts s) (d : Nat)
    (frame : ∀ r : Fin 31, r.val ≠ d → t.x r = s.x r) : OriginAliasesHold (originDropAlias facts d) t := by
  intro group member r rMember q qMember hr hq
  obtain ⟨original,present,inside⟩ := origin_drop_alias_member facts d group member
  rw [frame ⟨r,hr⟩ (inside r rMember).2,frame ⟨q,hq⟩ (inside q qMember).2]
  exact aliases original present r (inside r rMember).1 q (inside q qMember).1 hr hq

theorem origin_copy_aliases (facts : OriginState) (s t : Arm64.State)
    (aliases : OriginAliasesHold facts s) (d source : Reg)
    (output : ∀ bound : d.toNat < 31, t.x ⟨d.toNat,bound⟩ = s.readX source)
    (frame : ∀ r : Fin 31, r.val ≠ d.toNat → t.x r = s.x r) :
    OriginAliasesHold (originCopyGP facts d source) t := by
  by_cases destBound : d.toNat < 31
  · have copiedAliases : (originWriteGP facts d (originGP facts source)).aliases = (originDropAlias facts d.toNat).aliases := by
      simp [originWriteGP,destBound]
    by_cases sourceBound : source.toNat < 31
    · have valid : (d.toNat < 31 && source.toNat < 31) = true := by simp [destBound,sourceBound]
      unfold originCopyGP
      rw [if_pos valid]
      split
      · rename_i same
        have equal : d = source := eq_of_beq same
        subst source
        have all (r : Fin 31) : t.x r = s.x r := by
          by_cases same : r.val = d.toNat
          · have finEq : r = ⟨d.toNat,destBound⟩ := Fin.ext same
            rw [finEq,output destBound]
            simp [Arm64.State.readX,destBound]
          · exact frame r same
        intro group member r rMember q qMember hr hq
        rw [all ⟨r,hr⟩,all ⟨q,hq⟩]
        exact aliases group member r rMember q qMember hr hq
      · rename_i different
        have distinct : source.toNat ≠ d.toNat := by
          intro equal
          apply different
          exact beq_iff_eq.mpr (BitVec.eq_of_toNat_eq equal.symm)
        have related := origin_copy_related facts s aliases ⟨d.toNat,destBound⟩ ⟨source.toNat,sourceBound⟩ distinct
        have each (r : Nat)
            (member : r ∈ d.toNat::((originDropAlias facts d.toNat).aliases.find? (fun group => group.contains source.toNat)).getD [source.toNat])
            (bound : r < 31) : t.x ⟨r,bound⟩ = s.x ⟨source.toNat,sourceBound⟩ := by
          rcases List.mem_cons.mp member with same | tail
          · subst r
            rw [output destBound]
            simp [Arm64.State.readX,sourceBound]
          · rw [frame ⟨r,bound⟩ (related r tail).1]
            exact (related r tail).2 bound
        intro group member r rMember q qMember hr hq
        change group ∈ (d.toNat::_)::_ at member
        rcases List.mem_cons.mp member with same | tail
        · subst group
          exact (each r (by simpa only [copiedAliases] using rMember) hr).trans
            (each q (by simpa only [copiedAliases] using qMember) hq).symm
        · have original : group ∈ (originDropAlias facts d.toNat).aliases := by
            have filtered := List.mem_filter.mp tail
            exact copiedAliases ▸ filtered.1
          exact origin_drop_alias_transfer facts s t aliases d.toNat frame group original r rMember q qMember hr hq
    · unfold originCopyGP
      have invalid : (d.toNat < 31 && source.toNat < 31) = false := by simp [sourceBound]
      rw [if_neg (by rw [invalid]; decide)]
      simpa only [OriginAliasesHold,copiedAliases] using origin_drop_alias_transfer facts s t aliases d.toNat frame
  · unfold originCopyGP
    have invalid : (d.toNat < 31 && source.toNat < 31) = false := by simp [destBound]
    rw [if_neg (by rw [invalid]; decide)]
    have copiedAliases : (originWriteGP facts d (originGP facts source)).aliases = facts.aliases := by
      simp [originWriteGP,destBound]
    simp only [OriginAliasesHold,copiedAliases]
    intro group member r rMember q qMember hr hq
    rw [frame ⟨r,hr⟩ (by omega),frame ⟨q,hq⟩ (by omega)]
    exact aliases group member r rMember q qMember hr hq

theorem origin_move_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (d source : Reg) :
    OriginCoreHolds a host (originTransfer index (.logical .x64 .orr false d 31 (.shifted source .lsl 0)) facts)
      (Arm64.exec (.logical .x64 .orr false d 31 (.shifted source .lsl 0)) s) := by
  let instruction := Instr.logical .x64 .orr false d 31 (.shifted source .lsl 0)
  let t := Arm64.exec instruction s
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  have frame (r : Fin 31) (different : r.val ≠ d.toNat) : t.x r = s.x r := by
    apply origin_hardware_register_frame instruction form s r
    simp [instruction,SShape.Split.Values.hardwareEffects,STune.Checker.effects,
      SPromote.Static.effects,SPromote.Static.normalize,SPromote.Static.destination,SPromote.Static.register,different]
  have output (bound : d.toNat < 31) : t.x ⟨d.toNat,bound⟩ = s.readX source := by
    simp [t,instruction,Arm64.execLogical,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
      Arm64.operand,Arm64.shift,Arm64.State.readX,Arm64.State.writeX,bound,BitVec.shiftLeft_zero,BitVec.zero_or]
  exact ⟨origin_copy_registers a host facts s t holds.1 d source output frame,current.2.1,
    current.2.2.1,origin_copy_aliases facts s t holds.2.2.2 d source output frame⟩

#print axioms origin_move_core

#print axioms origin_copy_registers
end SDscan.Split.InlineIdent
