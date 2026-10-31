/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeHomes

/-! [inferred] Interpret each proposed register transfer in the pinned ISA.
Unknown tags assert no property. Known tags are copied, loaded from actual
initialized homes, or established by the literal entry-capacity/call words.
-- @ref LLP 0002.003#34-producers — interpret finite descriptor types over actual machine states.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values.Asm SShape.Split.Values.ProjectionAsm SShape.Split.Values.Scan
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem write_tag (env : Environment) (r : Row) (s : Arm64.State) (registers : Registers env r s)
    (rd : Reg) (bits : Addr) (tag : Nat) (value : Tag env tag bits) (stack : Bool) (q : Fin 31) :
    Tag env (destination r rd tag q.val) ((s.writeX rd bits stack).x q) := by
  rw [write_x]
  unfold destination
  by_cases same : q.val = rd.toNat
  · rw [if_pos same,if_pos same]; exact value
  · rw [if_neg same,if_neg same]; exact registers q

theorem call_tag (env : Environment) (index : Nat) (s : Arm64.State) (offset : Addr) (r : Row)
    (pc : s.pc = env.input.imageBase+BitVec.ofNat 64 (4*index))
    (checked : controlCheck index (.branch true offset) r = true) :
    Tag env (callType index offset) (s.pc+4) := by
  simp only [controlCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  have lower := checked.1.1.1
  have member := List.contains_iff_mem.mp checked.1.2
  simp only [Tag,if_neg (by omega : callType index offset ≠ 0),if_neg (by omega : callType index offset ≠ 1),
    if_neg (by omega : callType index offset ≠ 2),if_neg (by omega : callType index offset ≠ 3),
    if_neg (by omega : callType index offset ≠ 100)]
  refine ⟨index+1,member,?_⟩
  rw [pc]
  rw [Nat.mul_add,BitVec.ofNat_add]
  bv_omega

theorem after_types (env : Environment) (index : Nat) (i : Instr) (r : Row)
    (s : FragmentV1Machine.State) (registers : Registers env r s.machine) (homes : Homes env s)
    (valid : ∀ pair ∈ r.regs, pair.1 < 31) (base : s.machine.x 6 = env.input.frames)
    (pc : s.machine.pc = env.input.imageBase+BitVec.ofNat 64 (4*index))
    (control : controlCheck index i r = true) (effects : (SPromote.Static.effects i).isSome = true)
    (writeback : SClean.RegisterPath.noWriteback i = true)
    (safe : ∀ event ∈ Lower.accesses i s.machine, FragmentV1Machine.AccessAllowed s event)
    (q : Fin 31) : Tag env (afterType index i r q.val) ((Arm64.exec i s.machine).x q) := by
  unfold afterType
  split
  · rename_i offset
    exact write_tag env r s.machine registers 30 (s.machine.pc+4) (callType index offset)
      (call_tag env index s.machine offset r pc control) false q
  · rename_i rd rn
    rw [orr_reg_r]
    have zero : s.machine.readX (31#5) = 0 := rfl
    rw [zero]
    rw [show (0 : Addr) ||| s.machine.readX rn = s.machine.readX rn from BitVec.zero_or]
    exact write_tag env r s.machine registers rd (s.machine.readX rn) (regType r rn.toNat)
      (read_register env r s.machine registers valid rn) false q
  · rename_i rd rn
    rw [add_imm_r]
    have tag : Tag env (if regType r rn.toNat = 2 then 3 else 0) (s.machine.readX rn true+64) := by
      by_cases typed : regType r rn.toNat = 2
      · rw [if_pos typed]
        have physical := valid _ (reg_member r rn.toNat (by omega))
        have input := read_register env r s.machine registers valid rn
        rw [typed] at input
        have same : s.machine.readX rn = BitVec.ofNat 64 env.input.n := by simpa [Tag] using input
        have stackRead : s.machine.readX rn true = s.machine.readX rn := by simp [State.readX,physical]
        change s.machine.readX rn true+64 = BitVec.ofNat 64 (env.input.n+64)
        rw [stackRead,same,BitVec.ofNat_add]
        rfl
      · rw [if_neg typed]; trivial
    exact write_tag env r s.machine registers rd _ _ tag true q
  · rename_i rt offset
    have memoryTag := load_home env s homes base offset (safe _ (List.mem_singleton_self _))
    rw [load_x s.machine .x rt (6#5) (.offset offset) q (by decide) (offset_plain _)]
    unfold destination
    by_cases same : q.val = rt.toNat
    · rw [if_pos same,if_pos same]
      simpa [STune.Split.Values.loadValue,Arm64.address,State.readX,Arm64.Size.bytes] using memoryTag
    · rw [if_neg same,if_neg same]; exact registers q
  · by_cases defined : q.val ∈ definitions i
    · rw [if_pos defined]; trivial
    · rw [if_neg defined]
      cases found : SPromote.Static.effects i with
      | none => simp [found] at effects
      | some effect =>
        have absent : q.val ∉ effect.definitions := by simpa only [definitions,found,Option.map_some,Option.getD_some] using defined
        rw [SPromote.SummarySound.register_frame i effect found (SClean.RegisterPath.no_writeback i writeback) s.machine q absent]
        exact registers q

#print axioms after_types
end SDscan.Split.Line.ScalarTyping.Typing
