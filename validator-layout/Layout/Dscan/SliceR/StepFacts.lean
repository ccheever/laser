import Layout.Dscan.Relation

/-! [inferred] Actual ghost execution, interior boundaries and the shared
relation fields for the address replay. The old completion remains fixed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — each segment uses the same code and state for decoding, safety and relation.
-/
namespace Layout.Dscan.SliceR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def adrNext (s : MState) (off : Addr) : MState :=
  {s with machine := {s.machine.writeX 1 (s.machine.pc+off) with pc := s.machine.pc+4}}

theorem exec_address (s : Arm64.State) (off : Addr) :
    Arm64.exec (.adr false 1 off) s =
      {s.writeX 1 (s.pc+off) with pc := s.pc+4} := rfl

theorem word_adr (s : MState) (off : Addr) :
    Word.exec (.adr false 1 off) s = adrNext s off := by
  unfold Word.exec
  rw [exec_address]
  simp only [FragmentV1Machine.written,Conformance.stores,List.any_nil,Bool.or_false]
  rfl

theorem adr_mem (s : MState) (off : Addr) : (adrNext s off).machine.mem = s.machine.mem := by
  simp [adrNext,Arm64.State.writeX]

theorem adr_pc (s : MState) (off : Addr) : (adrNext s off).machine.pc = s.machine.pc+4 := rfl

theorem adr_reserved (off : Addr) : ReservedInstruction (.adr false 1 off) := by
  intro s
  change (s.writeX 1 (s.pc+off)).sp = s.sp ∧
    (s.writeX 1 (s.pc+off)).x 6 = s.x 6 ∧
    (s.writeX 1 (s.pc+off)).x 18 = s.x 18 ∧
    (s.writeX 1 (s.pc+off)).x 29 = s.x 29 ∧
    ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → (s.writeX 1 (s.pc+off)).v r = s.v r
  exact ⟨rfl,rfl,rfl,rfl,by intros; rfl⟩

theorem jump_reserved (off : Addr) : ReservedInstruction (.branch false off) := by
  intro s
  exact ⟨rfl,rfl,rfl,rfl,by intros; rfl⟩

theorem word_jump (t : MState) (off : Addr) :
    Word.exec (.branch false off) t = {t with machine := {t.machine with pc := t.machine.pc+off}} := by
  simp [Word.exec,Arm64.exec,FragmentV1Machine.written,Conformance.stores]

theorem adr_reached {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (typing : Typing run) (k : Nat) (s t : MState)
    (rel : Related run typing k s t)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.adr false 1 14760)) :
    FragmentV1Machine.run (k+1) p.initial = some (adrNext s 14760) := by
  apply Word.run_trans rel.reached
  have one : FragmentV1Machine.run 1 s = some (Word.exec (.adr false 1 14760) s) := by
    simp only [FragmentV1Machine.run,Word.step_eq s _ decoded]
    rfl
  simpa only [word_adr] using one

theorem adr_before {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (typing : Typing run) (k : Nat) (s t : MState)
    (before : k < run.fuel) (rel : Related run typing k s t)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.adr false 1 14760))
    (oldPC : s.machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*2337)) :
    k+1 < run.fuel := by
  have reached := adr_reached run typing k s t rel decoded
  by_cases interior : k+1 < run.fuel
  · exact interior
  · exfalso
    have equal : k+1 = run.fuel := by omega
    have final : adrNext s 14760 = run.final := by
      rw [equal,run.ran] at reached
      exact (Option.some.inj reached).symm
    have normal : run.final.machine.pc = p.initial.machine.x 30 := by
      have normal := run.normal
      change run.final.machine.pc = run.final.entry.machine.x 30 at normal
      have entry := Word.run_entry run.ran
      rw [entry,p.artifact.canonical] at normal
      exact normal
    have pc : (adrNext s 14760).machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*2338) := by
      rw [adr_pc,oldPC,next_address]
    have count : oldImage.words.length = 6105 := SDscan.word_count 4
    have nowrap := p.artifact.noWrap
    rw [p.artifact.extent,count] at nowrap
    have coordinate := coordinate_toNat p.a.imageBase (4*2338) (by omega)
    apply p.artifact.returnOutside
    rw [←normal,←final,pc]
    change p.a.imageBase.toNat ≤ _ ∧ _ < p.a.imageBase.toNat+4*oldImage.words.length
    rw [coordinate,count]
    omega

theorem adr_state {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (typing : Typing run) (k : Nat) (s t : MState)
    (before : k < run.fuel) (rel : Related run typing k s t)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.adr false 1 14760))
    (off' : Addr)
    (guard : value p.resume p.policy.oldPool p.policy.newPool .pool
      (s.machine.pc+14760) (t.machine.pc+off')) :
    AddressUse.Related p.resume p.policy.oldPool p.policy.newPool
      (p.policy.LiveRel p.resume (adrNext s 14760).initialized) (typing.env (k+1))
      (adrNext s 14760).machine (adrNext t off').machine := by
  have env := (typing.step k before s (.adr false 1 14760) rel.reached decoded).2
  simp only [siteAfter,site,afterRule] at env
  rw [env]
  exact (rel.state.write_kind 1 (by decide) .pool _ _ guard).pc _ _

/-- [inferred] An address step and its optional administrative jump do not
change memory, ghosts, or either entry snapshot. Only the PC needs a new cut. -/
theorem related_adr {c : Candidate} {e : Entry c} {p : Pairing e}
    (run : OldExecution p) (typing : Typing run) (k : Nat) (s t : MState)
    (before : k < run.fuel) (nextBefore : k+1 < run.fuel)
    (rel : Related run typing k s t)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.adr false 1 14760))
    (off' : Addr) (pc : Addr)
    (guard : value p.resume p.policy.oldPool p.policy.newPool .pool
      (s.machine.pc+14760) (t.machine.pc+off'))
    (mapped : CodeRel c.map p.a.imageBase e.a.imageBase (s.machine.pc+4) pc) :
    Related run typing (k+1) (adrNext s 14760)
      {adrNext t off' with machine := {(adrNext t off').machine with pc := pc}} := by
  refine ⟨by omega,adr_reached run typing k s t rel decoded,rel.oldEntry,rel.newEntry,
    ?_,rel.ghosts,rel.poolGhosts,?_,?_,fun _ => mapped,?_⟩
  · exact (adr_state run typing k s t before rel decoded off' guard).pc _ _
  · simpa only [adr_mem] using rel.oldPlaced
  · simpa only [adr_mem] using rel.newPlaced
  · intro terminal
    omega

end Layout.Dscan.SliceR
