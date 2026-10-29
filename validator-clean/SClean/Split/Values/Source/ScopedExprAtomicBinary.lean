/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprAtomicBinary.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprOperand
import SClean.Split.Values.Source.ScopedExprPure
import S4Homes.Recipe.ExpressionProof.Shape
import S4Homes.Recipe.ExpressionProof.BinarySyntax

/-!
[observed] Arithmetic uses R3.binary_result without alteration. The closed
S4Homes.Recipe.ExpressionProof.operand row supplies safe x1 code preserving x0 and all backing storage.
-- @ref LLP 0002.003#118-s4-the-route — replace only binary S4Homes.Recipe.ExpressionProof.operand preparation.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

private theorem operand_framed (ctx : S4Homes.Recipe.ExpressionProof.Context) (rhs : Expr) : S4Homes.R3.ExpressionProof.Framed (S4Homes.Recipe.ExpressionProof.operand ctx rhs) := by
  cases rhs with
  | «local» name => exact (S4Homes.R3.ExpressionProof.Framed.lift (S4Homes.Recipe.ExpressionProof.contextHome ctx name)).bind (fun home =>
      S4Homes.R3.ExpressionProof.Framed.of_actionCode _ _ (S4Homes.Recipe.homeOperand_recipe ctx.frame home))
  | len name => exact S4Homes.Recipe.ExpressionProof.framed_length_one ctx name
  | lit literal =>
    cases literal with
    | bool b => exact S4Homes.R3.ExpressionProof.Framed.constant 1 _
    | bits w bits => exact S4Homes.R3.ExpressionProof.Framed.constant 1 _
    | lane128 bits => exact S4Homes.R3.ExpressionProof.Framed.throw _
  | _ => exact S4Homes.R3.ExpressionProof.Framed.throw _

private theorem operand_tail (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (small : p.entry.frameBytes ≤ 32768) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish : Nat) (rhs : Expr) (left right value : Value)
    (op : BinOp) (sign : Signedness) (ty : Ty)
    (hc : S4Homes.Recipe.ExpressionProof.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hs : ActionSlice image (do S4Homes.Recipe.ExpressionProof.operand ctx rhs; binaryAction ty op sign) start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (hl : s.machine.x 0 = valueBits left) (atomic : S4Homes.Recipe.ExpressionProof.Atomic rhs = true)
    (he : Showcase.FragmentV1.eval ir.frame ir.state rhs = .ok right)
    (hdiv : op ≠ .div) (hrem : op ≠ .rem) (typed : ty.accepts left = true)
    (evaluated : evalBinary op sign left right = .ok value) :
    Result scopeFrame codeBase p image a ir s ctx depth finish value := by
  obtain ⟨tail, tailAction, pureTail, result⟩ := binary_result ty op sign left right value
    hdiv hrem typed evaluated
  have built : ∃ fresh output, (S4Homes.Recipe.ExpressionProof.operand ctx rhs).run {fresh} = .ok ((), output) := by
    obtain ⟨fresh, output, _, _, _, hb, _⟩ := hs
    change (do let (_, next) ← (S4Homes.Recipe.ExpressionProof.operand ctx rhs).run {fresh};
               (binaryAction ty op sign).run next) = .ok ((), output) at hb
    cases ho : (S4Homes.Recipe.ExpressionProof.operand ctx rhs).run {fresh} with
    | error e => simp [ho, bind, Except.bind] at hb
    | ok pair =>
      rcases pair with ⟨unit, next⟩
      cases unit
      exact ⟨fresh, next, ho⟩
  obtain ⟨code, action, frame, safe, bits, scope⟩ := operand_correct scopeFrame codeBase p candidate image h a ir s ctx rhs right
    hc hd small atomic built he
  have fullAction := R3.action_sequence _ _ _ _ action tailAction
  obtain ⟨hfinish, halign, _, hslice⟩ := ActionSlice.code image _ start finish (code++tail) fullAction hs
  have linear : Validator.Lower.FragmentV1.Recipe.linear (code++tail) = true := by
    simp only [linear_append, frame.linear, pureTail.linear, Bool.true_and]
  have hentry : s.entry.input = a := by obtain ⟨_, related⟩ := hd; exact related.snapshot.1
  have init : (Word.execute (code++tail) s).initialized = s.initialized := by
    rw [Word.execute_append, pureTail.initialized]
    exact execute_initialized_of_noStores code s frame.noStores
  apply result_readOnly scopeFrame codeBase p image a ir s ctx depth finish value (code++tail) h.allocation hd
  · exact (PublicSegments.append scopeFrame codeBase code tail s).mpr ⟨scope,FreeRecipes.no_access scopeFrame codeBase tail _ pureTail.access⟩
  · exact located_slice image a s start _ linear hslice halign hentry hpc
  · exact (Word.safe_append _ _ s).mpr ⟨safe, Word.safe_of_no_access _ _ pureTail.access⟩
  · rw [Word.execute_machine, linear_pc _ _ linear, hpc, hfinish, BitVec.ofNat_add, BitVec.add_assoc]
  · rw [Word.execute_machine, Lower.execList_append]
    exact result _ ((frame.other _ 0 (by decide) (by decide) (by decide)).trans hl) bits
  · rw [Word.execute_machine, Lower.execList_append, pureTail.mem, frame.mem]
  · exact init
  · rw [Word.execute_machine, Lower.execList_append, pureTail.sp, frame.sp]
  · rw [Word.execute_machine, Lower.execList_append, pureTail.v, frame.v]
  · intro r h0 h1 h16 h17
    rw [Word.execute_machine, Lower.execList_append, pureTail.other _ r h0 h1,
      frame.other _ r h1 h16 h17]

theorem binary_atomic_correct (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (small : p.entry.frameBytes ≤ 32768) (op : BinOp) (sign : Signedness) (lhs rhs : Expr)
    (atomic : S4Homes.Recipe.ExpressionProof.Atomic rhs = true) (ihl : CorrectFor scopeFrame codeBase p image lhs) :
    CorrectFor scopeFrame codeBase p image (.binary op sign lhs rhs) := by
  intro a ir s ctx depth start finish value hc hd hs hpc heval
  obtain ⟨_, supported, bound⟩ := S4Homes.Recipe.ExpressionProof.binary_supported image ctx depth start finish op sign lhs rhs hs
  have hdiv : op ≠ .div := by intro he; subst op; cases supported
  have hrem : op ≠ .rem := by intro he; subst op; cases supported
  have hexpr : S4Homes.Recipe.ExpressionProof.expression ctx depth (.binary op sign lhs rhs) = (do
      S4Homes.Recipe.ExpressionProof.expression ctx (depth+1) lhs
      S4Homes.Recipe.ExpressionProof.operand ctx rhs
      let ty ← Certificate.expressionType ctx lhs
      binaryAction ty op sign) := by
    rw [S4Homes.Recipe.ExpressionProof.binary_equation ctx depth op sign lhs rhs bound supported, atomic]
    rfl
  obtain ⟨ty, hty⟩ : ∃ ty, Certificate.expressionType ctx lhs = .ok ty := by
    obtain ⟨fresh, output, _, _, _, hb, _⟩ := hs
    rw [hexpr] at hb
    let prefix_ : Build Unit := do S4Homes.Recipe.ExpressionProof.expression ctx (depth+1) lhs; S4Homes.Recipe.ExpressionProof.operand ctx rhs
    have grouped : (do
        prefix_
        let ty ← Certificate.expressionType ctx lhs
        binaryAction ty op sign).run {fresh} = .ok ((), output) := by
      simpa only [prefix_, bind_assoc] using hb
    exact builder_type _ _ _ _ _ grouped
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨left, hleft, hrest⟩ := S4Homes.Recipe.ExpressionProof.bind_success _ _ _ heval
  obtain ⟨right, hright, evaluated⟩ := S4Homes.Recipe.ExpressionProof.bind_success _ _ _ hrest
  have typed := S4Homes.Recipe.ExpressionProof.type_correct p candidate image h a ir s ctx hc hd lhs ty left hty hleft
  obtain ⟨tail, tailAction, _⟩ := binary_result ty op sign left right value hdiv hrem typed evaluated
  let rest : Build Unit := do S4Homes.Recipe.ExpressionProof.operand ctx rhs; binaryAction ty op sign
  have framed : S4Homes.R3.ExpressionProof.Framed rest := (operand_framed ctx rhs).bind (fun _ => S4Homes.R3.ExpressionProof.Framed.of_actionCode _ _ tailAction)
  have full : ActionSlice image (do S4Homes.Recipe.ExpressionProof.expression ctx (depth+1) lhs; rest) start finish := by
    change ActionSlice image (S4Homes.Recipe.ExpressionProof.expression ctx depth (.binary op sign lhs rhs)) start finish at hs
    rw [hexpr, hty] at hs
    exact hs
  obtain ⟨middle, child, suffix⟩ := ActionSlice.sequence image _ _ start finish framed full
  obtain ⟨t, path, pc, bits, related, frame, old⟩ := ihl a ir s ctx (depth+1) start middle left
    hc hd child hpc hleft
  have post := operand_tail scopeFrame codeBase p candidate image h small a ir t ctx depth middle finish rhs left right value
    op sign ty hc related suffix pc bits atomic hright hdiv hrem typed evaluated
  exact Result.prepend scopeFrame codeBase p image a ir s t ctx depth finish value path
    (fun addr outside => frame addr (fun k hk hkl j hj => outside k (by omega) hkl j hj))
    (fun k hk hkl => old k (by omega) hkl) post

#print axioms binary_atomic_correct
end SClean.Split.Values.Source.ScopedExpr
