import SDscan.Split.InlineIdent.Replay.ControlValues

/-! [inferred] ADR writes the same value when its two actual PCs agree.
-- @ref LLP 0002.003#34-producers — frame unrelated registers through the actual hardware destination set.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_adr_live (number next : Nat) (facts : ReplayFacts number)
    (edge : next ∈ (replayRow number).next) (page : Bool) (rd : Reg) (offset : Addr)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .adr page rd offset)
    (summary : SPromote.Static.Effects) (checked : SPromote.Static.effects (.adr page rd offset) = some summary)
    (uses definitions : List Nat) (raw : SShape.Split.Values.hardwareEffects (.adr page rd offset) = some (uses,definitions))
    (source target : Arm64.State) (live : ReplayLive (replayRow number).live source target) (pc : source.pc = target.pc) :
    ReplayLive (replayRow next).live (Arm64.exec (.adr page rd offset) source) (Arm64.exec (.adr page rd offset) target) := by
  have computed : SShape.Split.Values.hardwareEffects (.adr page rd offset) = some
      (summary.uses.filter (· < 34),summary.definitions.filter (· < 34)) := by
    simp only [SShape.Split.Values.hardwareEffects,STune.Checker.effects,checked,Bind.bind,Option.bind_some,Pure.pure]
  have defEq : summary.definitions.filter (· < 34) = definitions := congrArg Prod.snd (Option.some.inj (computed.symm.trans raw))
  apply replay_hardware_live number next facts edge (.adr page rd offset) uses definitions helper inlineSite actual raw rfl source target live
  intro key member
  rw [←defEq] at member
  have defined := (List.mem_filter.mp member).1
  have shape : some (SPromote.Static.normalize ⟨[],SPromote.Static.destination rd⟩) = some summary := checked
  rw [←Option.some.inj shape] at defined
  simp only [SPromote.SummarySound.mem_normalize_definitions,SPromote.Static.destination,Bool.false_eq_true,
    ite_false,List.append_nil,SPromote.Static.register] at defined
  split at defined
  · rename_i valid
    have destination : key = rd.toNat := List.mem_singleton.mp defined
    have physical : key < 31 := by omega
    simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,↓reduceDIte]
    change (source.writeX rd ((if page then source.pc &&& ~~~(4095#64) else source.pc)+offset)).x ⟨key,physical⟩ =
      (target.writeX rd ((if page then target.pc &&& ~~~(4095#64) else target.pc)+offset)).x ⟨key,physical⟩
    simp [Arm64.State.writeX,valid,destination,pc]
  · contradiction

#print axioms replay_adr_live
end SDscan.Split.InlineIdent
