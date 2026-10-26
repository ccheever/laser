import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Site

/-!
[inferred] The argument loop is exposed in source order. Each value actual
retains its own recipeExpression window and the exact checked destination home;
buffer and inout setup remain ordinary sub-builders of the same window.
-- @ref LLP 0002.003#34-producers — split actual argument expressions before parameter stores.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

theorem arguments_cons (ctx : Context) (callee : FunctionFrame)
    (param : Param) (params : List Param) (arg : CallArg) (args : List CallArg) :
    arguments ctx callee (param :: params) (arg :: args) =
      (do recipePrepareArgument ctx callee param arg; arguments ctx callee params args) := by
  simp only [arguments, List.zip_cons_cons, List.forIn_cons, bind_assoc, pure_bind]

theorem argument_windows_cons (whole : BuildState) (ctx : Context) (callee : FunctionFrame)
    (param : Param) (params : List Param) (arg : CallArg) (args : List CallArg)
    (start finish : Nat)
    (window : Window whole (arguments ctx callee (param :: params) (arg :: args)) start finish) :
    ∃ middle, Window whole (recipePrepareArgument ctx callee param arg) start middle ∧
      Window whole (arguments ctx callee params args) middle finish := by
  rw [arguments_cons] at window
  obtain ⟨_, middle, first, last⟩ := window_bind whole _ _ (tail_prepareArgument _ _ _ _)
    (fun _ => tail_arguments _ _ _ _) start finish window
  exact ⟨middle, first, last⟩

theorem value_argument_windows (whole : BuildState) (ctx : Context) (callee : FunctionFrame)
    (name : Name) (expr : Expr) (start finish : Nat)
    (window : Window whole (recipePrepareArgument ctx callee (.value name) (.value expr)) start finish) :
    ∃ home middle, FragmentV1Alloc.home callee name = .ok home ∧
      Window whole (recipeExpression ctx 0 expr) start middle ∧
      Window whole (slot false 0 callee home.offset) middle finish := by
  unfold recipePrepareArgument at window
  obtain ⟨_, middle, first, rest⟩ := window_bind whole _ _ (tail_expression _ _ _)
    (fun _ => tail_bind _ _ (tail_lift _) (fun _ => tail_slot _ _ _ _)) start finish window
  obtain ⟨home, found, last⟩ := window_lift whole _ _ middle finish rest
  exact ⟨home, middle, found, first, last⟩

theorem buffer_argument_windows (whole : BuildState) (ctx : Context) (callee : FunctionFrame)
    (spec : BufferParam) (actual : Name) (start finish : Nat)
    (window : Window whole (recipePrepareArgument ctx callee (.buffer spec) (.buffer actual)) start finish) :
    ∃ descriptor baseEnd baseStored lengthEnd,
      FragmentV1Alloc.descriptor callee spec.name = .ok descriptor ∧
      Window whole (bufferPart ctx actual false 0) start baseEnd ∧
      Window whole (slot false 0 callee descriptor.baseOffset) baseEnd baseStored ∧
      Window whole (bufferPart ctx actual true 0) baseStored lengthEnd ∧
      Window whole (slot false 0 callee descriptor.lengthOffset) lengthEnd finish := by
  unfold recipePrepareArgument at window
  obtain ⟨descriptor, found, window⟩ := window_lift whole _ _ start finish window
  obtain ⟨_, baseEnd, baseWindow, rest⟩ := window_bind whole _ _ (tail_bufferPart _ _ _ _)
    (fun _ => tail_bind _ _ (tail_slot _ _ _ _) (fun _ =>
      tail_bind _ _ (tail_bufferPart _ _ _ _) (fun _ => tail_slot _ _ _ _))) start finish window
  obtain ⟨_, baseStored, storeBaseWindow, rest⟩ := window_bind whole _ _ (tail_slot _ _ _ _)
    (fun _ => tail_bind _ _ (tail_bufferPart _ _ _ _) (fun _ => tail_slot _ _ _ _)) baseEnd finish rest
  obtain ⟨_, lengthEnd, lengthWindow, storeLengthWindow⟩ := window_bind whole _ _ (tail_bufferPart _ _ _ _)
    (fun _ => tail_slot _ _ _ _) baseStored finish rest
  exact ⟨descriptor, baseEnd, baseStored, lengthEnd, found,
    baseWindow, storeBaseWindow, lengthWindow, storeLengthWindow⟩

theorem home_lookup (frame : FunctionFrame) (name : Name) (home : Home)
    (found : FragmentV1Alloc.home frame name = .ok home) : home ∈ frame.homes ∧ home.name = name := by
  cases selected : frame.homes.find? (·.name == name) with
  | none => simp [FragmentV1Alloc.home, requireSome, selected] at found
  | some actual =>
    have same : actual = home := by simpa only [FragmentV1Alloc.home, requireSome, selected, Except.ok.injEq] using found
    subst actual
    exact ⟨List.mem_of_find?_eq_some selected, by simpa using List.find?_some selected⟩

theorem descriptor_lookup (frame : FunctionFrame) (name : Name) (home : DescriptorHome)
    (found : FragmentV1Alloc.descriptor frame name = .ok home) : home ∈ frame.descriptors ∧ home.name = name := by
  cases selected : frame.descriptors.find? (·.name == name) with
  | none => simp [FragmentV1Alloc.descriptor, requireSome, selected] at found
  | some actual =>
    have same : actual = home := by simpa only [FragmentV1Alloc.descriptor, requireSome, selected, Except.ok.injEq] using found
    subst actual
    exact ⟨List.mem_of_find?_eq_some selected, by simpa using List.find?_some selected⟩

#print axioms argument_windows_cons
#print axioms value_argument_windows
#print axioms buffer_argument_windows
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
