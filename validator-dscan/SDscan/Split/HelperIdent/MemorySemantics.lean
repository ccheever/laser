import SDscan.Split.HelperIdent.ContextPure

/-! [inferred] Actual scalar memory instructions depend on their physical
address and payload operands. No memory read equality is inferred from safety.
-- @ref LLP 0002.003#34-producers — separate instruction semantics from contextual read footprints.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.Static
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem memory_uses (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (summary : Effects)
    (shape : effects (.memory load size rt rn mode) = some summary) :
    ∀ q ∈ SPromote.Static.register rn ++ addressInputs mode ++ (if load then [] else SPromote.Static.register rt), q ∈ summary.uses := by
  let slot := match size,rn.toNat,mode with
    | .x,6,.offset off => if plan (100000+off.toNat) ≠ 100000+off.toNat then [100000+off.toNat] else []
    | _,_,_ => []
  change some (normalize ⟨(SPromote.Static.register rn++addressInputs mode++if load then [] else SPromote.Static.register rt)++if load then slot else [],
    (if load then destination rt else [])++if load then [] else slot⟩) = some summary at shape
  intro q member
  rw [←Option.some.inj shape,SPromote.SummarySound.mem_normalize_uses]
  exact List.mem_append_left _ member

theorem memory_address (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (summary : Effects)
    (shape : effects (.memory load size rt rn mode) = some summary) (source target : Arm64.State)
    (inputs : SPromote.PureSound.EqualInputs summary.uses source target) (stack : source.sp = target.sp) :
    (Arm64.address source rn mode).1 = (Arm64.address target rn mode).1 := by
  have demanded := memory_uses load size rt rn mode summary shape
  have base := SPromote.PureSound.read_width summary.uses source target inputs stack .x64 rn true
    (fun q member => demanded q (List.mem_append_left _ (List.mem_append_left _ member)))
  simp only [State.read,Arm64.Width.bits,BitVec.setWidth_eq] at base
  cases mode with
  | offset off => simp only [Arm64.address,base]
  | pre off => simp only [Arm64.address,base]
  | post off => simp only [Arm64.address,base]
  | reg rm ext shift =>
    have offset := SPromote.PureSound.read_input summary.uses source target inputs rm
      (fun q member => demanded q (List.mem_append_left _ (List.mem_append_right _ member)))
    simp only [Arm64.address,base,offset]

theorem memory_payload (size : Size) (rt rn : Reg) (mode : Address) (summary : Effects)
    (shape : effects (.memory false size rt rn mode) = some summary) (source target : Arm64.State)
    (inputs : SPromote.PureSound.EqualInputs summary.uses source target) : source.readX rt = target.readX rt := by
  apply SPromote.PureSound.read_input summary.uses source target inputs rt
  intro q member
  exact memory_uses false size rt rn mode summary shape q (List.mem_append_right _ member)

theorem memory_load_state (s : Arm64.State) (size : Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (noWB : SClean.RegisterPath.noWriteback (.memory true size rt rn mode) = true) :
    Arm64.exec (.memory true size rt rn mode) s =
      {s.writeX rt ((s.mem.readLE (Arm64.address s rn mode).1 size.bytes).setWidth 64) with pc := s.pc+(4#64)} := by
  cases mode <;> cases size <;>
    simp_all [SClean.RegisterPath.noWriteback,Lower.exec_memory,Arm64.execMemory,Arm64.address,Arm64.writeback]

theorem memory_store_state (s : Arm64.State) (size : Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (noWB : SClean.RegisterPath.noWriteback (.memory false size rt rn mode) = true) :
    Arm64.exec (.memory false size rt rn mode) s =
      {s with mem := s.mem.writeLE (Arm64.address s rn mode).1 size.bytes ((s.readX rt).setWidth (8*size.bytes)), pc := s.pc+(4#64)} := by
  cases mode <;> cases size <;>
    simp_all [SClean.RegisterPath.noWriteback,Lower.exec_memory,Arm64.execMemory,Arm64.address,Arm64.writeback,
      Arm64.Size.bytes,BitVec.setWidth_setWidth_of_le]

#print axioms memory_address
#print axioms memory_store_state
end SDscan.Split.HelperIdent.Contextual
