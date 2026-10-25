import Validator.Lower.FragmentV1.Simulation.Expressions.Results
import Validator.Showcase.LexerCore.Rules.Names
import Std.Data.TreeMap.Lemmas

/-!
[inferred] Resolve compiler lookup maps to the unique layouts and source
local declarations. The runtime and builder cannot silently choose different homes.
-- @ref LLP 0002.003#34-producers — relate checked allocation lookup to source frame lookup.
-/
namespace Validator.Lower.FragmentV1.Simulation.Expressions
open Showcase.FragmentV1
open Showcase.FragmentV1.Hoare.CoreRules

set_option backward.isDefEq.respectTransparency false

theorem valid_function_names (p : Program) (h : p.validate = .ok ()) :
    (p.functions.map (·.name)).Nodup := by
  apply nodup_of_distinct
  cases hd : distinct (p.functions.map (·.name)) with
  | true => rfl
  | false =>
    unfold Program.validate at h
    simp only [hd, Bool.not_false, Bool.true_or, ite_true] at h
    contradiction

theorem frame_unique (p : Program) (image : Image) (hvalid : p.validate = .ok ())
    (ha : AllocationValid p image.allocation) (left right : FunctionFrame)
    (hl : left ∈ image.allocation.frames) (hr : right ∈ image.allocation.frames)
    (he : left.function = right.function) : left = right := by
  apply name_injective (name := FunctionFrame.function) _ hl hr he
  rw [ha.1]
  exact valid_function_names p hvalid

theorem context_local_names (p : Program) (image : Image) (ir : Config)
    (ctx : Certificate.Context) (hc : ContextAt p image ir ctx) :
    (ctx.fn.locals.map (·.name)).Nodup := by
  apply nodup_of_distinct
  have hs := hc.2.2.2.2.2.2.1
  cases hd : distinct (ctx.fn.locals.map (·.name)) with
  | true => rfl
  | false =>
    unfold staticFrame allocateFrame at hs
    simp only [hd, Bool.not_false, ite_true] at hs
    contradiction

theorem context_home_names (p : Program) (image : Image) (ir : Config)
    (ctx : Certificate.Context) (hc : ContextAt p image ir ctx)
    (ha : AllocationValid p image.allocation) : (ctx.frame.homes.map (·.name)).Nodup := by
  rw [((ha.2.2.1 ctx.frame hc.2.2.2.2.1).2.2.2.2.2.2.2.1 ctx.fn
    (by
      have hf := hc.2.2.1
      unfold Program.function at hf
      cases he : p.functions.find? (·.name == ir.frame.function) with
      | none => simp [he, Option.toExcept] at hf
      | some fn =>
        have same : fn = ctx.fn := by simpa [he, Option.toExcept] using hf
        exact same ▸ List.mem_of_find?_eq_some he)
    (hc.2.2.2.1.trans hc.2.2.2.2.2.1.symm)).1]
  exact context_local_names p image ir ctx hc

private theorem map_home_member (homes : List Home) (initial : Std.TreeMap Name Home Ord.compare)
    (name : Name) (home : Home)
    (hinit : ∀ n h, initial[n]? = some h → h ∈ homes ∧ h.name = n)
    (h : (homes.foldl (fun map h => map.insert h.name h) initial)[name]? = some home) :
    home ∈ homes ∧ home.name = name := by
  induction homes generalizing initial with
  | nil => exact hinit name home h
  | cons head tail ih =>
    have member (map : Std.TreeMap Name Home Ord.compare)
        (rest : List Home) (n : Name) (value : Home)
        (hin : ∀ n h, map[n]? = some h → h ∈ head :: tail ∧ h.name = n)
        (hinrest : ∀ h ∈ rest, h ∈ head :: tail)
        (hv : (rest.foldl (fun map h => map.insert h.name h) map)[n]? = some value) :
        value ∈ head :: tail ∧ value.name = n := by
      induction rest generalizing map with
      | nil => exact hin n value hv
      | cons first rest ihr =>
        apply ihr (map.insert first.name first) ?_ (fun h hh => hinrest h (by simp [hh])) hv
        intro key val he
        rw [Std.TreeMap.getElem?_insert] at he
        split at he
        · have eq : first = val := Option.some.inj he
          subst val
          exact ⟨hinrest first (by simp), by simpa only [Std.compare_eq_eq_iff_eq] using ‹Ord.compare first.name key = .eq›⟩
        · exact hin key val he
    exact member initial (head::tail) name home hinit (fun _ h => h) h

theorem contextHome_member (p : Program) (image : Image) (ir : Config)
    (ctx : Certificate.Context) (hc : ContextAt p image ir ctx) (name : Name) (home : Home)
    (h : Certificate.contextHome ctx name = .ok home) : home ∈ ctx.frame.homes ∧ home.name = name := by
  have hh : ctx.locations[name]? = some home := by
    unfold Certificate.contextHome Certificate.requireSome at h
    cases he : ctx.locations[name]? with
    | none => simp [he] at h
    | some actual =>
      have eq : actual = home := by simpa [he] using h
      exact congrArg some eq
  rw [hc.2.2.2.2.2.2.2] at hh
  exact map_home_member _ {} name home (by intro n h he; simp at he) hh

#print axioms frame_unique
#print axioms contextHome_member
end Validator.Lower.FragmentV1.Simulation.Expressions
