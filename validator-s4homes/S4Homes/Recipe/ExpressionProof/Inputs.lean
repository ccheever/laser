import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Context
import Validator.Lower.FragmentV1.ExpressionLeaves

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/Inputs.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Input facts for arbitrary local leaves, including indirect homes.
The unique home selected by the builder is the one carrying BindingRel's
canonical value and alias witness.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — local expressions read related cells.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1
open FragmentV1Alloc
open Showcase.FragmentV1.Hoare.CoreRules

open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem context_function_member (p : Program) (image : Image) (ir : Config)
    (ctx : Certificate.Context) (hc : ContextAt p image ir ctx) : ctx.fn ∈ p.functions := by
  have hf := hc.2.2.1
  unfold Program.function at hf
  cases he : p.functions.find? (·.name == ir.frame.function) with
  | none => simp [he, Option.toExcept] at hf
  | some fn =>
    have same : fn = ctx.fn := by simpa [he, Option.toExcept] using hf
    exact same ▸ List.mem_of_find?_eq_some he

theorem context_home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (ir : Config) (ctx : Certificate.Context)
    (hc : ContextAt p image ir ctx) (home : Home) (hh : home ∈ ctx.frame.homes) :
    home.ty ≠ .lane128 := by
  have hl := (h.allocation.2.2.1 ctx.frame hc.2.2.2.2.1).2.2.2.2.2.2.2.1
    ctx.fn (context_function_member p image ir ctx hc)
    (hc.2.2.2.1.trans hc.2.2.2.2.2.1.symm)
  obtain ⟨decl, hd, hn, hty⟩ := (hl.2.2.1 home hh).2.1
  have hnolane := (Recipe.CompilerFacts.compiled_shape p candidate image h.compiled).2
  have hfn : ctx.fn.locals.any (fun decl => decl.ty == .lane128) = false :=
    Bool.eq_false_iff.mpr (List.any_eq_false.mp hnolane ctx.fn (context_function_member p image ir ctx hc))
  have hdecl := List.any_eq_false.mp hfn decl hd
  intro eq
  rw [← hty, eq] at hdecl
  contradiction

/-- Full local input relation at exactly the context's selected home. -/
theorem local_input (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (name : Name) (value : Value) (home : Home)
    (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hh : contextHome ctx name = .ok home)
    (heval : ir.frame.read ir.state name = .ok value) :
    home ∈ ctx.frame.homes ∧ home.ty.accepts value = true ∧
    (if home.register.isSome && !home.indirect then
      s.machine.x (home.register.getD 0) = valueBits value
     else
      let target := if home.indirect then s.machine.mem.readLE (homeAddress a ctx.frame home) 8
        else homeAddress a ctx.frame home
      SlotInitialized s target ∧ home.ty.read s.machine.mem target = value ∧
      s.machine.mem.readLE target 8 = valueBits value) := by
  obtain ⟨hhome, hname⟩ := contextHome_member p image ir ctx hc name home hh
  obtain ⟨pc, hs⟩ := hd
  obtain ⟨layout, hl, hf, hb, _⟩ := hs.current
  have same : layout = ctx.frame := frame_unique p image h.valid h.allocation layout ctx.frame hl
    hc.2.2.2.2.1 (hf.trans hc.2.2.2.2.2.1.symm)
  subst layout
  obtain ⟨binding, hbinding, hbname, hvalue⟩ := Expression.read_binding ir.frame ir.state name value heval
  obtain ⟨actual, ham, haname, haty, _, hbits⟩ := hb binding hbinding
  have sameHome : actual = home := name_injective
    (context_home_names p image ir ctx hc h.allocation) ham hhome
    (haname.trans (hbname.trans hname.symm))
  subst actual
  obtain ⟨htype, hbits⟩ := hbits value hvalue
  exact ⟨hhome, haty ▸ htype, by simpa only [withPC, SlotInitialized, Bool.true_and, haty] using hbits⟩

/-- Indirect local reads retain an actual ancestor home, with a checked slot bound. -/
theorem local_alias (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (name : Name) (value : Value) (home : Home)
    (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hh : contextHome ctx name = .ok home)
    (heval : ir.frame.read ir.state name = .ok value) (hind : home.indirect = true) :
    ∃ ancestor ∈ image.allocation.frames, ∃ ancestorHome ∈ ancestor.homes,
      s.machine.mem.readLE (homeAddress a ctx.frame home) 8 = homeAddress a ancestor ancestorHome := by
  obtain ⟨hhome, hname⟩ := contextHome_member p image ir ctx hc name home hh
  obtain ⟨pc, hs⟩ := hd
  obtain ⟨layout, hl, hf, hb, _⟩ := hs.current
  have same : layout = ctx.frame := frame_unique p image h.valid h.allocation layout ctx.frame hl
    hc.2.2.2.2.1 (hf.trans hc.2.2.2.2.2.1.symm)
  subst layout
  obtain ⟨binding, hbinding, hbname, _⟩ := Expression.read_binding ir.frame ir.state name value heval
  obtain ⟨actual, ham, haname, _, halias, _⟩ := hb binding hbinding
  have sameHome : actual = home := name_injective
    (context_home_names p image ir ctx hc h.allocation) ham hhome
    (haname.trans (hbname.trans hname.symm))
  subst actual
  obtain ⟨_, caller, _, ancestor, ha, _, ancestorHome, hah, _, _, _, htarget, _⟩ := halias hind
  exact ⟨ancestor, ha, ancestorHome, hah, by simpa only [withPC, hind, ite_true] using htarget⟩

#print axioms context_home_scalar
#print axioms local_input
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
