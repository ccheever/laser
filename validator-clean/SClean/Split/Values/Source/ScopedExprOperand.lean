/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprOperand.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprInduction
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.ExpressionProof.Operands

/-!
[inferred] The existing operand theorem supplies actual code, values and safety.
Successful builder output uniquely identifies that code with a private-home
or constant recipe, which has public scope.
-- @ref LLP 0002.003#118-s4-the-route — retain public scope without re-proving atomic operand values.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open Validator.Lower.FragmentV1.Recipe
set_option maxRecDepth 1000000
set_option maxHeartbeats 300000
set_option backward.isDefEq.respectTransparency false

private theorem code_unique (action : Build Unit) (xs ys : List Arm64.Instr)
    (hx : R3.ActionCode action xs) (hy : R3.ActionCode action ys) : xs = ys := by
  have same := congrArg Prod.snd (Except.ok.inj ((hx {}).symm.trans (hy {})))
  have items := congrArg (fun s : BuildState => s.items.reverse) same
  have mapped : xs.map Validator.Lower.FragmentV1.Encode.Item.instruction = ys.map Validator.Lower.FragmentV1.Encode.Item.instruction := by
    simpa only [List.append_nil,←List.map_reverse,List.reverse_reverse] using items
  exact (List.map_inj_right (fun _ _ eq => Validator.Lower.FragmentV1.Encode.Item.instruction.inj eq)).mp mapped

private theorem descriptor_member (layout : FunctionFrame) (name : Name) (d : DescriptorHome)
    (lookup : descriptor layout name = .ok d) : d ∈ layout.descriptors := by
  unfold descriptor at lookup
  cases found : layout.descriptors.find? (·.name == name) with
  | none => simp [found,requireSome] at lookup
  | some actual =>
    have same : actual = d := Except.ok.inj (by simpa only [found,requireSome] using lookup)
    exact same ▸ List.mem_of_find?_eq_some found

theorem operand_free (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image)
    (ir : Config) (ctx : Certificate.Context) (rhs : Expr) (code : List Arm64.Instr)
    (context : Simulation.ContextAt p image ir ctx) (small : p.entry.frameBytes ≤ 32768)
    (atomic : S4Homes.Recipe.ExpressionProof.Atomic rhs = true)
    (built : ∃ fresh output, (S4Homes.Recipe.ExpressionProof.operand ctx rhs).run {fresh} = .ok ((),output))
    (action : R3.ActionCode (S4Homes.Recipe.ExpressionProof.operand ctx rhs) code) :
    code.all EntryScope.free = true := by
  cases rhs with
  | lit literal =>
    cases literal with
    | bool b =>
      have same := code_unique _ _ _ action (R3.action_constant 1 (if b then 1 else 0))
      rw [same]
      exact FreeRecipes.constant _ _
    | bits width bits =>
      have same := code_unique _ _ _ action (R3.action_constant 1 (bits.setWidth 64))
      rw [same]
      exact FreeRecipes.constant _ _
    | lane128 bits => cases atomic
  | «local» name =>
    obtain ⟨home,lookup⟩ : ∃ home, Certificate.contextHome ctx name = .ok home := by
      obtain ⟨fresh,output,built⟩ := built
      cases lookup : Certificate.contextHome ctx name with
      | error e => simp only [S4Homes.Recipe.ExpressionProof.operand,S4Homes.Recipe.ExpressionProof.contextHome,lookup] at built; cases built
      | ok home => exact ⟨home,rfl⟩
    have recipe : R3.ActionCode (S4Homes.Recipe.ExpressionProof.operand ctx (.local name))
        (S4Homes.Recipe.homeOperandCode ctx.frame home) := by
      simp only [S4Homes.Recipe.ExpressionProof.operand,S4Homes.Recipe.ExpressionProof.contextHome,lookup]
      exact S4Homes.Recipe.homeOperand_recipe ctx.frame home
    have same := code_unique _ _ _ action recipe
    rw [same]
    obtain ⟨member,_named⟩ := contextHome_member p image ir ctx context name home lookup
    have slot : home.offset ∈ ctx.frame.slots := by
      simp [FunctionFrame.slots,List.mem_map.mpr ⟨home,member,rfl⟩]
    have bounds := FreeRecipes.allocated_slot p image.allocation h.allocation small ctx.frame context.2.2.2.2.1 home.offset slot
    exact FreeRecipes.home_operand ctx.frame home bounds.1 bounds.2
  | len name =>
    have notPrivate : (name == ctx.program.entry.frameArea) = false := by
      apply Bool.eq_false_iff.mpr
      intro isPrivate
      obtain ⟨fresh,output,built⟩ := built
      simp only [S4Homes.Recipe.ExpressionProof.operand,S4Homes.Recipe.ExpressionProof.bufferPart,isPrivate,ite_true] at built
      cases built
    cases poolLookup : ctx.program.constants.find? (·.name == name) with
    | some pool =>
      have recipe : R3.ActionCode (S4Homes.Recipe.ExpressionProof.operand ctx (.len name))
          (compactConstant 1 (BitVec.ofNat 64 pool.bytes.length)) := by
        simp only [S4Homes.Recipe.ExpressionProof.operand,S4Homes.Recipe.ExpressionProof.bufferPart,notPrivate,Bool.false_eq_true,ite_false,ite_true,poolLookup]
        exact R3.action_constant 1 _
      rw [code_unique _ _ _ action recipe]
      exact FreeRecipes.constant _ _
    | none =>
      obtain ⟨d,lookup⟩ : ∃ d, descriptor ctx.frame name = .ok d := by
        obtain ⟨fresh,output,built⟩ := built
        cases lookup : descriptor ctx.frame name with
        | error e =>
          simp only [S4Homes.Recipe.ExpressionProof.operand,S4Homes.Recipe.ExpressionProof.bufferPart,notPrivate,Bool.false_eq_true,ite_false,ite_true,poolLookup,lookup] at built
          cases built
        | ok d => exact ⟨d,rfl⟩
      have recipe : R3.ActionCode (S4Homes.Recipe.ExpressionProof.operand ctx (.len name))
          (compactMemoryAt true .x 1 6 (ctx.frame.offset+d.lengthOffset)) := by
        simp only [S4Homes.Recipe.ExpressionProof.operand,S4Homes.Recipe.ExpressionProof.bufferPart,notPrivate,Bool.false_eq_true,ite_false,ite_true,poolLookup,lookup]
        exact R3.action_memoryAt true .x 1 6 _
      rw [code_unique _ _ _ action recipe]
      have member := descriptor_member ctx.frame name d lookup
      have slot : d.lengthOffset ∈ ctx.frame.slots := by
        have offset : d.lengthOffset ∈ ctx.frame.descriptors.flatMap (fun d => [d.baseOffset,d.lengthOffset]) :=
          List.mem_flatMap.mpr ⟨d,member,by simp⟩
        simp only [FunctionFrame.slots,List.mem_append,offset,or_true,true_or]
      have bounds := FreeRecipes.allocated_slot p image.allocation h.allocation small ctx.frame context.2.2.2.2.1 d.lengthOffset slot
      exact FreeRecipes.frame true 1 _ bounds.1 bounds.2
  | _ => cases atomic

theorem operand_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (source : FragmentV1Machine.State)
    (ctx : Certificate.Context) (rhs : Expr) (value : Value)
    (context : Simulation.ContextAt p image ir ctx) (related : R3.DataRel p image a ir source)
    (small : p.entry.frameBytes ≤ 32768) (atomic : S4Homes.Recipe.ExpressionProof.Atomic rhs = true)
    (built : ∃ fresh output, (S4Homes.Recipe.ExpressionProof.operand ctx rhs).run {fresh} = .ok ((),output))
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state rhs = .ok value) :
    ∃ code, R3.ActionCode (S4Homes.Recipe.ExpressionProof.operand ctx rhs) code ∧
      S4Homes.Recipe.ExpressionProof.OperandCode code ∧ Word.Safe code source ∧
      (Lower.execList code source.machine).x 1 = valueBits value ∧ PublicScope.Path frame codeBase code source := by
  obtain ⟨code,action,framed,safe,bits⟩ := S4Homes.Recipe.ExpressionProof.operand_correct p candidate image h
    a ir source ctx rhs value context related atomic built evaluated
  exact ⟨code,action,framed,safe,bits,EntryScope.free_path frame codeBase code source
    (operand_free p candidate image h ir ctx rhs code context small atomic built action)⟩

#print axioms operand_free
#print axioms operand_correct
end SClean.Split.Values.Source.ScopedExpr
