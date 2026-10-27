import SInline.Snapshots
import SInline.Environments
import Validator.Showcase.LexerLeaf.Simple.Common

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — connect snapshots to the callee's value inputs without changing direct aliases.
namespace SInline.Arguments
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def bindValues (pairs : List (Name × Expr)) (values : List Value) : List Snapshots.Item :=
  (pairs.zip values).map fun ((name,expression),value) => ⟨name,expression,value⟩

theorem member_pair (member : item ∈ bindValues pairs values) : (item.name,item.expression) ∈ pairs := by
  obtain ⟨⟨⟨name,expression⟩,value⟩,zipMember,equal⟩ := List.mem_map.mp member
  cases equal
  exact (List.of_mem_zip zipMember).1

theorem bind_names (pairs : List (Name × Expr)) (values : List Value)
    (length : pairs.length = values.length) :
    (bindValues pairs values).map (·.name) = pairs.map Prod.fst := by
  induction pairs generalizing values with
  | nil => cases values <;> simp_all [bindValues]
  | cons pair pairs ih =>
    cases values with
    | nil => simp at length
    | cons value values =>
      simp only [List.length_cons,Nat.add_right_cancel_iff] at length
      simpa only [bindValues,List.zip_cons_cons,List.map_cons] using congrArg (pair.1::·) (ih values length)

theorem bind_assignments (pairs : List (Name × Expr)) (values : List Value)
    (length : pairs.length = values.length) :
    (bindValues pairs values).map (fun i => Stmt.assign i.name i.expression) =
      pairs.map (fun (n,e) => Stmt.assign n e) := by
  induction pairs generalizing values with
  | nil => cases values <;> simp_all [bindValues]
  | cons pair pairs ih =>
    cases values with
    | nil => simp at length
    | cons value values =>
      simp only [List.length_cons,Nat.add_right_cancel_iff] at length
      simpa only [bindValues,List.zip_cons_cons,List.map_cons] using
        congrArg (Stmt.assign pair.1 pair.2::·) (ih values length)

theorem bind_values (pairs : List (Name × Expr)) (values : List Value) :
    (bindValues pairs values).map (fun i => (i.name,i.value)) = (pairs.map Prod.fst).zip values := by
  induction pairs generalizing values with
  | nil => simp [bindValues]
  | cons pair pairs ih =>
    cases values with
    | nil => simp [bindValues]
    | cons value values =>
      simpa only [bindValues,List.zip_cons_cons,List.map_cons] using
        congrArg ((pair.1,value)::·) (ih values)

theorem typed_from_parameters (f : Frame) (sourceLocals targetLocals : List Local)
    (names : Name → Name) (items : List Snapshots.Item) (parameters : Hoare.Symbolic.Env)
    (shape : f.bindings.map (·.decl) = targetLocals)
    (values : items.map (fun i => (i.name,i.value)) = Alpha.renameEnv names parameters)
    (types : ∀ pair ∈ parameters, ∃ decl ∈ sourceLocals,
      decl.name = pair.1 ∧ decl.ty.accepts pair.2 = true)
    (mapped : ∀ decl ∈ sourceLocals,
      (targetLocals.find? (·.name == names decl.name)).map (·.ty) = some decl.ty) :
    ∀ item ∈ items, ∃ binding, f.binding item.name = .ok binding ∧ binding.decl.ty.accepts item.value = true := by
  intro item member
  have pairMember : (item.name,item.value) ∈ Alpha.renameEnv names parameters := by
    rw [←values]
    exact List.mem_map.mpr ⟨item,member,rfl⟩
  obtain ⟨⟨n,v⟩,sourceMember,equal⟩ := List.mem_map.mp pairMember
  obtain ⟨decl,declMember,named,accepted⟩ := types (n,v) sourceMember
  have typeChecked := mapped decl declMember
  rw [named] at typeChecked
  cases found : targetLocals.find? (·.name == names n) with
  | none => simp only [found,Option.map_none] at typeChecked; contradiction
  | some targetDecl =>
    have sameType : targetDecl.ty = decl.ty := by
      simpa only [found,Option.map_some,Option.some.injEq] using typeChecked
    obtain ⟨binding,bound,bindingDecl⟩ := binding_of_decl shape found
    have sameName : names n = item.name := congrArg Prod.fst equal
    have sameValue : v = item.value := congrArg Prod.snd equal
    refine ⟨binding,sameName ▸ bound,?_⟩
    rw [bindingDecl,sameType,←sameValue]
    exact accepted

theorem inputs_after (before after : Config) (items : List Snapshots.Item)
    (parameters stateInputs : List (Name × Value))
    (assigned : ∀ item ∈ items, after.frame.read after.state item.name = .ok item.value)
    (kept : ∀ n, n ∉ items.map (·.name) → after.frame.read after.state n = before.frame.read before.state n)
    (parameterValues : items.map (fun i => (i.name,i.value)) = parameters)
    (stateFresh : ∀ pair ∈ stateInputs, pair.1 ∉ items.map (·.name))
    (state : Inputs before stateInputs) : Inputs after (parameters ++ stateInputs) := by
  intro pair member
  rcases List.mem_append.mp member with parameter | borrowed
  · rw [←parameterValues] at parameter
    obtain ⟨item,itemMember,equal⟩ := List.mem_map.mp parameter
    cases equal
    exact assigned item itemMember
  · rw [kept pair.1 (stateFresh pair borrowed)]
    exact state pair borrowed

theorem code_with (pairs : List (Name × Expr)) (values : List Value) (body : Stmt)
    (length : pairs.length = values.length) :
    block (pairs.map (fun (n,e) => Stmt.assign n e) ++ [body]) =
      Snapshots.codeWith (bindValues pairs values) (.seq body .skip) := by
  have assignments := bind_assignments pairs values length
  rw [←assignments]
  simp only [block,List.foldr_append,List.foldr_cons,List.foldr_nil,Snapshots.codeWith,List.foldr_map]

end SInline.Arguments
