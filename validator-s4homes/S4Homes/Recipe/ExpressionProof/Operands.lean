import S4Homes.Recipe.ExpressionProof.PcTransport
import S4Homes.Recipe.ExpressionProof.Inputs
import S4Homes.Recipe.ExpressionProof.Induction
import S4Homes.Recipe.HomeFrame
import S4Homes.Recipe.LengthOperand

/-!
[observed] Operand values and safety reuse the closed E-home/E-length rows.
[inferred] A direct RHS preserves x0 and every byte/initialization bit; only
x1/x16/x17 and PC can change. No temporary store is required.
-- @ref LLP 0002.003#118-s4-the-route — compose expression-local operands with the unchanged boundary relation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open R3 R3.ExpressionProof
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure OperandCode (code : List Arm64.Instr) : Prop where
  linear : FragmentV1.Recipe.linear code = true
  mem : ∀ s : Arm64.State, (Lower.execList code s).mem = s.mem
  sp : ∀ s : Arm64.State, (Lower.execList code s).sp = s.sp
  v : ∀ s : Arm64.State, (Lower.execList code s).v = s.v
  other : ∀ (s : Arm64.State) (r : Fin 31), r ≠ 1 → r ≠ 16 → r ≠ 17 →
    (Lower.execList code s).x r = s.x r
  noStores : ∀ i ∈ code, ∀ state, Arm64.Conformance.stores i state = []

theorem OperandCode.constant (value : Addr) : OperandCode (compactConstant 1 value) where
  linear := compactConstant_linear _ _
  mem s := compactConstant_mem s 1 value
  sp s := compact_sp 1 value s
  v s := compact_v 1 value s
  other s r h1 _ _ := compactConstant_other s 1 r value h1
  noStores := compact_noStores 1 value

theorem OperandCode.load (base : Fin 31) (off : Nat) :
    OperandCode (compactMemoryAt true .x 1 base off) where
  linear := compactLoad_linear _ _ _ _
  mem s := compactMemoryAt_load_mem s .x 1 base off (by decide)
  sp s := compactLoad_sp s .x 1 base off (by decide)
  v s := compactLoad_v s .x 1 base off (by decide)
  other s r h1 _ h17 := compactMemoryAt_load_other s .x 1 base r off (by decide) h1 h17
  noStores := compactLoad_noStores .x 1 base off

theorem OperandCode.home (layout : FunctionFrame) (home : Home) :
    OperandCode (homeOperandCode layout home) where
  linear := homeOperand_linear layout home
  mem := homeOperand_mem layout home
  sp := homeOperand_sp layout home
  v := homeOperand_v layout home
  other := homeOperand_other layout home
  noStores := homeOperand_noStores layout home

private theorem action_code_unique (action : Build Unit) (xs ys : List Arm64.Instr)
    (hx : R3.ActionCode action xs) (hy : R3.ActionCode action ys) : xs = ys := by
  have same := congrArg Prod.snd (Except.ok.inj ((hx {}).symm.trans (hy {})))
  have items := congrArg (fun s : BuildState => s.items.reverse) same
  have mapped : xs.map Encode.Item.instruction = ys.map Encode.Item.instruction := by
    simpa only [List.append_nil, ← List.map_reverse, List.reverse_reverse] using items
  exact (List.map_inj_right (fun _ _ eq => Encode.Item.instruction.inj eq)).mp mapped

private theorem length_frame (ctx : Context) (name : Name)
    (built : ∃ fresh output, (bufferPart ctx name true 1).run {fresh} = .ok ((), output)) :
    ∃ code, R3.ActionCode (bufferPart ctx name true 1) code ∧ OperandCode code := by
  by_cases hp : (name == ctx.program.entry.frameArea) = true
  · obtain ⟨fresh, output, hb⟩ := built
    simp only [bufferPart, hp, ite_true] at hb
    cases hb
  · cases he : ctx.program.constants.find? (·.name == name) with
    | some pool =>
      refine ⟨compactConstant 1 (BitVec.ofNat 64 pool.bytes.length), ?_, OperandCode.constant _⟩
      simp only [bufferPart, hp, Bool.false_eq_true, ite_false, ite_true, he]
      change R3.ActionCode (FragmentV1Alloc.constant (reg 1) _) _
      exact R3.action_constant 1 _
    | none =>
      obtain ⟨d, hd⟩ : ∃ d, descriptor ctx.frame name = .ok d := by
        obtain ⟨fresh, output, hb⟩ := built
        cases hd : descriptor ctx.frame name with
        | error e => simp only [bufferPart, hp, Bool.false_eq_true, ite_false, ite_true, he, hd] at hb; cases hb
        | ok d => exact ⟨d, rfl⟩
      refine ⟨compactMemoryAt true .x 1 6 (ctx.frame.offset+d.lengthOffset), ?_, OperandCode.load _ _⟩
      simp only [bufferPart, hp, Bool.false_eq_true, ite_false, ite_true, he, hd]
      intro initial
      change (FragmentV1Alloc.slot true 1 ctx.frame d.lengthOffset).run initial = _
      exact R3.action_memoryAt true .x 1 6 _ initial

def Atomic (rhs : Expr) : Bool :=
  match rhs with
  | .local _ | .len _ | .lit (.bool _) | .lit (.bits _ _) => true
  | _ => false

def operand (ctx : Context) (rhs : Expr) : Build Unit :=
  match rhs with
  | .local name => do readHome nozeroWide ctx.frame (← contextHome ctx name) 1
  | .len name => bufferPart ctx name true 1
  | .lit (.bool b) => constant 1 (if b then 1 else 0)
  | .lit (.bits _ bits) => constant 1 (bits.setWidth 64)
  | _ => throw (.unsupported "non-atomic RHS")

theorem operand_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (rhs : Expr) (value : Value)
    (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (atomic : Atomic rhs = true)
    (built : ∃ fresh output, (operand ctx rhs).run {fresh} = .ok ((), output))
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state rhs = .ok value) :
    ∃ code, R3.ActionCode (operand ctx rhs) code ∧ OperandCode code ∧ Word.Safe code s ∧
      (Lower.execList code s.machine).x 1 = valueBits value := by
  cases rhs with
  | lit literal =>
    have same : literal = value := Except.ok.inj evaluated
    subst value
    cases literal with
    | bool b =>
      exact ⟨compactConstant 1 _, R3.action_constant 1 _, OperandCode.constant _,
        Word.safe_of_no_access _ _ (PureCode.constant 1 (Or.inr rfl) _).access,
        compactConstant_value _ _ _⟩
    | bits width bits =>
      exact ⟨compactConstant 1 _, R3.action_constant 1 _, OperandCode.constant _,
        Word.safe_of_no_access _ _ (PureCode.constant 1 (Or.inr rfl) _).access,
        compactConstant_value _ _ _⟩
    | lane128 bits => cases atomic
  | «local» name =>
    obtain ⟨home, lookup⟩ : ∃ home, contextHome ctx name = .ok home := by
      obtain ⟨fresh, output, hb⟩ := built
      cases hh : contextHome ctx name with
      | error e => simp only [operand, hh] at hb; cases hb
      | ok home => exact ⟨home, rfl⟩
    obtain ⟨binding, member, named, defined⟩ := Expression.read_binding ir.frame ir.state name value evaluated
    obtain ⟨pc, related⟩ := hd
    obtain ⟨layout, hl, hf, bindings, _⟩ := related.current
    have same := frame_unique p image h.valid h.allocation layout ctx.frame hl hc.2.2.2.2.1
      (hf.trans hc.2.2.2.2.2.1.symm)
    subst layout
    obtain ⟨actual, hm, hn, ht, safe, bits⟩ := defined_home_operand p image h.allocation a ir
      (withPC s pc) related ctx.frame hc.2.2.2.2.1 bindings binding member value defined
    obtain ⟨homeMember, homeName⟩ := contextHome_member p image ir ctx hc name home lookup
    have same : actual = home := Showcase.FragmentV1.Hoare.CoreRules.name_injective
      (context_home_names p image ir ctx hc h.allocation) hm homeMember
      (hn.trans (named.trans homeName.symm))
    subst actual
    obtain ⟨_, _, canonical⟩ := local_input p candidate image h a ir s ctx name value home hc
      ⟨pc, related⟩ lookup evaluated
    have stored : R3.HomeValue a ctx.frame home s.machine value := by
      unfold R3.HomeValue
      split at canonical
      · rename_i hp
        simpa only [if_pos hp] using canonical
      · rename_i hp
        simpa only [if_neg hp] using canonical.2
    refine ⟨homeOperandCode ctx.frame home, ?_, OperandCode.home _ _,
      homeOperand_safe_withPC _ _ s pc safe, homeOperand_value a ctx.frame home s.machine value related.frameBase stored⟩
    simp only [operand, lookup]
    intro initial
    change (readHome nozeroWide ctx.frame home 1).run initial = _
    exact homeOperand_recipe ctx.frame home initial
  | len name =>
    obtain ⟨code, action, linear, safe, bits, _⟩ := length_operand atomicWide p candidate image h
      a ir s (wideContext ctx) name value ⟨rfl, hc⟩ hd built evaluated
    obtain ⟨framedCode, framedAction, frame⟩ := length_frame ctx name built
    have same := action_code_unique _ code framedCode action framedAction
    subst framedCode
    exact ⟨code, action, frame, safe, bits⟩
  | _ => cases atomic

#print axioms operand_correct
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
