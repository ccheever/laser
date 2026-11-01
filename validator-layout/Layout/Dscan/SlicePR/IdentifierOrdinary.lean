import Layout.Dscan.SlicePR.IdentifierNative
import SDscan.Split.Bridge.SliceO.Ordinary
import Layout.Dscan.SlicePR.ShapedReads

/-! [inferred] Ordinary identifier replay transports actual byte addresses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain link exclusion from the stronger shape domain.
-/
namespace Layout.Dscan.SlicePR.Identifiers
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Bridge SDscan.Split.InlineIdent
open SDscan.Split.Bridge.SliceO
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem ordinary_guard (old : SShape.Run) (number : Nat) (facts : ReplayFacts number)
    (instruction : Instr) (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction)
    (source target : FragmentV1Machine.State)
    (stack : source.machine.sp = target.machine.sp) (pc : source.machine.pc = target.machine.pc)
    (live : ReplayLive (replayRow number).live source.machine target.machine)
    (domain : ReadGuard old.a instruction source) : ReadGuard old.a instruction target := by
  intro size rt rn mode instructionEq ordinary byte small
  have sourceActual := actual.trans instructionEq
  clear actual
  subst instruction
  have form := hardware_form (replayRow number).index facts.indexBound
  rw [sourceActual] at form
  obtain ⟨summary,_uses,_definitions,checked,_raw⟩ := source_effects _ form
  have inputs := replay_static_inputs number facts _ summary helper inlineSite sourceActual rfl checked
    source.machine target.machine live
  have noWriteback : SShape.Split.Control.noWriteback (.memory true size rt rn mode) = true := by
    have parts : SShape.Split.Control.noWriteback (.memory true size rt rn mode) = true ∧
        (SPromote.Static.effects (.memory true size rt rn mode)).isSome = true := by
      simpa [originHardwareForm,scalarIsCall] using form
    exact parts.1
  have plain : STune.Split.Control.plainMode mode := by
    cases mode <;> simp_all [SShape.Split.Control.noWriteback,STune.Split.Control.plainMode]
  have addresses := SShape.Split.Control.address_agree summary.uses source.machine target.machine inputs stack rn mode plain
    (SShape.Split.Control.memory_effect_address true size rt rn mode summary checked)
  rw [←addresses,←pc]
  exact domain size rt rn mode rfl ordinary byte small

theorem advance_one (c : IdentifierContext) (slots : List Nat) (head tail : List Instr) (instruction : Instr)
    (split : c.old.shaped = head++instruction::tail)
    (target : FragmentV1Machine.State) (related : IdentifierRelated c slots head target)
    (decoded : Arm64.decode (target.machine.mem.readLE target.machine.pc 4) = some instruction)
    (inCode : CodePC (after 1).words (after 1).codeBitmap target.entry.input.imageBase target.machine.pc)
    (safe : ∀ event ∈ Lower.accesses instruction target.machine, AccessAllowed target event)
    (reserved : ReservedInstruction instruction) (footprint : Footprint c.old.a slots instruction target)
    (readGuard : ReadGuard c.old.a instruction target)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) (Word.exec instruction target))
    (pc : (Word.exec instruction (Word.execute head c.old.target)).machine.pc = (Word.exec instruction target).machine.pc)
    (boundary : (head++[instruction] = c.old.shaped ∧ IdentifierExit c (Word.exec instruction target)) ∨
      (head++[instruction] ≠ c.old.shaped ∧ ∃ number, number < 4669 ∧
        OriginReplayBoundary c.old number (Word.execute (head++[instruction]) c.old.target) ∧
        ReplayLive (replayRow number).live (Word.execute (head++[instruction]) c.old.target).machine
          (Word.exec instruction target).machine ∧
        ReplayMemory c.old.a (replayRow number).live (Word.execute (head++[instruction]) c.old.target)
          (Word.exec instruction target))) :
    ReadAdvance c slots head instruction tail target := by
  have path : EncodedPath (before 2) (ReplayPolicy c.old.a slots) [instruction] target :=
    ⟨⟨decoded,trivial⟩,⟨inCode,trivial⟩,⟨⟨safe,reserved,footprint⟩,trivial⟩⟩
  refine ⟨[instruction],tail,[instruction],rfl,by simp,path,⟨readGuard,trivial⟩,?_⟩
  change IdentifierRelated c slots (head++[instruction]) (Word.exec instruction target)
  refine ⟨?_,?_,?_,?_,?_,?_,?_,runtime,boundary⟩
  · exact ⟨tail,by simpa only [List.append_assoc,List.singleton_append] using split⟩
  · obtain ⟨code,targetEq,prior⟩ := related.history
    refine ⟨code++[instruction],?_,?_⟩
    · rw [Word.execute_append,←targetEq]
      rfl
    · exact encoded_append (before 2) (ReplayPolicy c.old.a slots) code [instruction] c.run.target prior
        (by rw [←targetEq]; exact path)
  · exact related.entry
  · change (Word.execute (head++[instruction]) c.old.target).entry.regions = target.entry.regions
    simpa only [Word.execute_entry] using related.regions
  · simpa only [Word.execute_append,Word.execute] using pc
  · simp only [Word.execute_append,Word.execute]
    exact (reserved (Word.execute head c.old.target).machine).1.trans
      (related.stack.trans (reserved target.machine).1.symm)
  · intro r lo hi
    simp only [Word.execute_append,Word.execute]
    exact ((reserved (Word.execute head c.old.target).machine).2.2.2.2 r lo hi).trans
      ((related.vectors r lo hi).trans ((reserved target.machine).2.2.2.2 r lo hi).symm)

theorem ordinary : ∀ (c : IdentifierContext) (slots : List Nat), GoodSlots slots →
    PolicyPath (Footprint c.old.a slots) c.old.shaped c.old.target →
    ∀ head instruction tail target,
      c.old.shaped = head++instruction::tail → IdentifierRelated c slots head target →
      (Word.execute head c.old.target).machine.pc ≠ c.old.a.imageBase+7328 →
      (Word.execute head c.old.target).machine.pc ≠ c.old.a.imageBase+13440 →
      ReadAdvance c slots head instruction tail target := by
  intro c slots _good policy head instruction tail target split related notHelper notInline
  have notDone : head ≠ c.old.shaped := by
    intro same
    have lengths := congrArg List.length split
    simp only [List.length_append,List.length_cons] at lengths
    rw [same] at lengths
    omega
  obtain ⟨number,bound,boundary,live,memory⟩ := related.boundary.resolve_left (by intro done; exact notDone done.1) |>.2
  have current := origin_replay_current c.old head tail instruction split number boundary
  have facts := replay_facts number bound
  have helper : (replayRow number).index ≠ 1832 := by
    intro same
    apply notHelper
    simpa [same] using current.2.2.2
  have inlineSite : (replayRow number).index ≠ 3360 := by
    intro same
    apply notInline
    simpa [same] using current.2.2.2
  have actual := current.2.2.1.symm
  have reserved := SShape.Split.Safety.target_reserved (replayRow number).index facts.indexBound
  change ReservedInstruction (sourceInstruction (replayRow number).index) at reserved
  rw [actual] at reserved
  have sourceFootprint : Footprint c.old.a slots instruction (Word.execute head c.old.target) := by
    rw [split,policy_append] at policy
    exact policy.2.1
  have footprint := ordinary_footprint c.old.a slots number facts instruction helper inlineSite actual _ target
    related.stack live sourceFootprint
  have readGuard := ordinary_guard c.old number facts instruction helper inlineSite actual
    (Word.execute head c.old.target) target related.stack related.pc live (by
      have domain := ShapedReads.shaped_domain c.old
      rw [split,ShapedReads.path_append] at domain
      exact domain.2.1)
  have finish := advance_one c slots head tail instruction split target related
  cases tail with
  | nil =>
    have result := terminal_step c slots head instruction split number bound facts helper inlineSite boundary target related live memory
    exact finish result.decoded result.inCode result.safe reserved footprint readGuard result.runtime result.pc (Or.inl ⟨split.symm,result.final⟩)
  | cons next rest =>
    obtain ⟨successor,edge,nextBoundary⟩ := origin_replay_next c.old head instruction next rest split number helper inlineSite boundary
    have result := nonterminal_step c.old head (next::rest) instruction split number successor bound facts edge helper inlineSite actual
      current.2.2.2 target related.runtime (input_base c slots head target related) related.regions related.stack related.pc live memory
    apply finish result.decoded result.inCode result.safe reserved footprint readGuard result.runtime result.pc
    apply Or.inr
    refine ⟨?_,successor,facts.nextBound successor edge,nextBoundary,?_,?_⟩
    · intro same
      have lengths := congrArg List.length split
      simp only [List.length_append,List.length_cons] at lengths
      have sameLengths := congrArg List.length same
      simp only [List.length_append,List.length_singleton] at sameLengths
      omega
    · simpa only [Word.execute_append,Word.execute] using result.live
    · simpa only [Word.execute_append,Word.execute] using result.memory


end Layout.Dscan.SlicePR.Identifiers
