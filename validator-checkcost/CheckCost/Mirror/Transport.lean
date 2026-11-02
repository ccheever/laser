import Validator.Lower.FragmentV1.CertificateLexerParts.Base
import Init.Data.Range.Lemmas

-- @ref LLP 0010.002#3-stages — transport the mirrored computation once.
namespace CheckCost.Mirror
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open ConcreteCertificate (state item node call)

set_option maxRecDepth 10000
set_option maxHeartbeats 4000000

def Related (c : Certificate.Build α) (a : Lower.FragmentV1Alloc.Build α) : Prop :=
  ∀ s, c (state s) = (a s).map (fun (v, s) => (v, state s))

theorem related_pure (v : α) : Related (pure v) (pure v) := by
  intro s
  rfl

theorem related_bind {c : Certificate.Build α} {a : Lower.FragmentV1Alloc.Build α}
    {cf : α → Certificate.Build β} {af : α → Lower.FragmentV1Alloc.Build β}
    (h : Related c a) (hf : ∀ x, Related (cf x) (af x)) :
    Related (c >>= cf) (a >>= af) := by
  intro s
  change (c (state s) >>= fun (x, t) => cf x t) =
    ((a s >>= fun (x, t) => af x t).map fun (v, t) => (v, state t))
  rw [h s]
  cases ha : a s with
  | error e => rfl
  | ok result => exact hf result.1 result.2

theorem related_lift (v : Except CompileError α) :
    Related (monadLift v) (monadLift v) := by
  intro s
  cases v <;> rfl

theorem related_throw (e : CompileError) :
    Related (throw e : Certificate.Build α) (throw e : Lower.FragmentV1Alloc.Build α) := by
  intro s
  rfl

theorem related_ite (p : Prop) [Decidable p]
    {ct cf : Certificate.Build α} {athen af : Lower.FragmentV1Alloc.Build α}
    (ht : p → Related ct athen) (hf : ¬p → Related cf af) :
    Related (if p then ct else cf) (if p then athen else af) := by
  by_cases h : p <;> simp only [h, if_true, if_false] <;> first | exact ht h | exact hf h

theorem related_option (v : Option β)
    {cn : Certificate.Build α} {an : Lower.FragmentV1Alloc.Build α}
    {cs : β → Certificate.Build α} {as : β → Lower.FragmentV1Alloc.Build α}
    (hn : Related cn an) (hs : ∀ x, Related (cs x) (as x)) :
    Related (match v with | some x => cs x | _ => cn)
      (match v with | some x => as x | _ => an) := by
  cases v with
  | none => exact hn
  | some x => exact hs x

theorem related_forIn (xs : List α) (init : β)
    (cf : α → β → Certificate.Build (ForInStep β))
    (af : α → β → Lower.FragmentV1Alloc.Build (ForInStep β))
    (h : ∀ x b, Related (cf x b) (af x b)) :
    Related (forIn xs init cf) (forIn xs init af) := by
  induction xs generalizing init with
  | nil => simpa only [List.forIn_nil] using related_pure init
  | cons x xs ih =>
    simp only [List.forIn_cons]
    apply related_bind (h x init)
    intro step
    cases step with
    | done b => exact related_pure b
    | yield b => exact ih b

theorem related_range (xs : Std.Legacy.Range) (init : β)
    (cf : Nat → β → Certificate.Build (ForInStep β))
    (af : Nat → β → Lower.FragmentV1Alloc.Build (ForInStep β))
    (h : ∀ x b, Related (cf x b) (af x b)) :
    Related (forIn xs init cf) (forIn xs init af) := by
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  exact related_forIn _ _ _ _ h

def context (ctx : Lower.FragmentV1Alloc.Context) : Certificate.Context :=
  ⟨ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

def exits (e : Lower.FragmentV1Alloc.Exits) : Certificate.Exits := ⟨e.returned, e.broken, e.continued⟩

theorem emit_eq (i : Encode.Item) : Related (Certificate.emit (item i)) (Lower.FragmentV1Alloc.emit i) := by
  intro s
  rfl

theorem ins_eq (i : Arm64.Instr) : Related (Certificate.ins i) (Lower.FragmentV1Alloc.ins i) := emit_eq (.instruction i)

theorem mark_eq (l : String) : Related (Certificate.mark l) (Lower.FragmentV1Alloc.mark l) := emit_eq (.label l)

theorem freshLabel_eq : Related Certificate.freshLabel Lower.FragmentV1Alloc.freshLabel := by
  intro s
  rfl

theorem emit_branch_eq (link : Bool) (target : String) :
    Related (Certificate.emit (.branch link target)) (Lower.FragmentV1Alloc.emit (.branch link target)) :=
  emit_eq (.branch link target)

theorem emit_branchCond_eq (cond : BitVec 4) (target : String) :
    Related (Certificate.emit (.branchCond cond target)) (Lower.FragmentV1Alloc.emit (.branchCond cond target)) :=
  emit_eq (.branchCond cond target)

theorem emit_compareBranch_eq (w : Arm64.Width) (nz : Bool) (r : Arm64.Reg) (target : String) :
    Related (Certificate.emit (.compareBranch w nz r target)) (Lower.FragmentV1Alloc.emit (.compareBranch w nz r target)) :=
  emit_eq (.compareBranch w nz r target)

theorem emit_adr_eq (r : Arm64.Reg) (target : String) :
    Related (Certificate.emit (.adr r target)) (Lower.FragmentV1Alloc.emit (.adr r target)) :=
  emit_eq (.adr r target)

#print axioms related_bind
#print axioms related_forIn
#print axioms related_range
end CheckCost.Mirror
