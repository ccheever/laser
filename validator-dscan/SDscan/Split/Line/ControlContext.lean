import SDscan.Split.Line.MemoryContext
import SDscan.Split.Line.Pure

/-! [inferred] Same-coordinate calls retain their real LR payload. All
other branch forms carry data unchanged; their PC equality uses read operands.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — replay the actual branch and call semantics.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def controlOnly : Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => false

theorem agree_weaken (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (subset : ∀ key ∈ afterKeys, key ∈ beforeKeys) :
    Agree afterKeys source target :=
  ⟨fun r member => same.1 r (subset r.val member),fun member => same.2.1 (subset 32 member),
    fun r member => same.2.2 r (subset (64+r.val) member)⟩

theorem control_agree (instruction : Instr) (eligible : controlOnly instruction = true)
    (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (pc : source.pc = target.pc)
    (carry : ∀ key ∈ afterKeys, key ∉ (effects instruction).2 → key ∈ beforeKeys) :
    Agree afterKeys (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  cases instruction with
  | branch link off =>
    cases link with
    | false =>
      apply agree_weaken beforeKeys afterKeys source target same
      intro key member
      exact carry key member (by simp [effects])
    | true =>
      change Agree afterKeys (source.writeX 30 (source.pc+4) false) (target.writeX 30 (target.pc+4) false)
      apply write_gp_agree beforeKeys afterKeys source target same 30 _ _ (by rw [pc])
      intro key member absent
      exact carry key member (by simpa [effects,gpKey] using absent)
  | branchCond cond off | compareBranch _ _ _ off | testBranch _ _ _ off | branchReg _ _ =>
    apply agree_weaken beforeKeys afterKeys source target same
    intro key member
    exact carry key member (by simp [effects,SPromote.Static.effects,SPromote.Static.normalize,SPromote.Static.ordered])
  | _ => simp only [controlOnly] at eligible <;> contradiction

theorem adr_agree (page : Bool) (d : Reg) (off : Addr)
    (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (pc : source.pc = target.pc)
    (carry : ∀ key ∈ afterKeys, key ∉ (effects (.adr page d off)).2 → key ∈ beforeKeys) :
    Agree afterKeys (Arm64.exec (.adr page d off) source) (Arm64.exec (.adr page d off) target) := by
  change Agree afterKeys
    (source.writeX d ((if page then source.pc &&& ~~~(4095#64) else source.pc)+off) false)
    (target.writeX d ((if page then target.pc &&& ~~~(4095#64) else target.pc)+off) false)
  apply write_gp_agree beforeKeys afterKeys source target same d _ _ (by rw [pc])
  intro key member absent
  exact carry key member (by simpa [effects,SPromote.Static.effects,SPromote.SummarySound.mem_normalize_definitions,
    SPromote.Static.destination,SPromote.Static.register,gpKey] using absent)

theorem control_pc (instruction : Instr) (eligible : controlOnly instruction = true)
    (keys : List Nat) (source target : Arm64.State) (same : Agree keys source target)
    (pc : source.pc = target.pc) (stack : source.sp = target.sp)
    (inputs : ∀ key ∈ (effects instruction).1, key ∈ keys) :
    (Arm64.exec instruction source).pc = (Arm64.exec instruction target).pc := by
  cases instruction with
  | branch link off => cases link <;> simpa only [Arm64.exec,pc]
  | branchCond cond off =>
    have flags : source.flags = target.flags := same.2.1 (inputs 32 (by simp [effects,SPromote.Static.effects]))
    simp only [Arm64.exec,pc,flags]
  | compareBranch width nonzero rt off =>
    have value := read_gp_agree keys source target same stack rt false
      (fun key member => inputs key (by simpa [effects,SPromote.Static.effects,SPromote.Static.normalize,
        SPromote.Static.register,gpKey] using member))
    simp only [Arm64.exec,Arm64.State.read,value,pc]
  | testBranch nonzero rt bit off =>
    have value := read_gp_agree keys source target same stack rt false
      (fun key member => inputs key (by simpa [effects,SPromote.Static.effects,SPromote.Static.normalize,
        SPromote.Static.register,gpKey] using member))
    simp only [Arm64.exec,value,pc]
  | branchReg rt ret =>
    have value := read_gp_agree keys source target same stack rt false
      (fun key member => inputs key (by simpa [effects,SPromote.Static.effects,SPromote.Static.normalize,
        SPromote.Static.register,gpKey] using member))
    exact value
  | _ => simp only [controlOnly] at eligible <;> contradiction

#print axioms control_agree
#print axioms control_pc
end SDscan.Split.Line
