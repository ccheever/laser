import S4Shape.V2.Program
import S4Shape.EmitCode

-- @ref LLP 0002.003#118-s4-the-route — prove entry ABI shape through compaction without evaluating root execution.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1Alloc
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

private theorem find_filter_names (locals : List Local) (needed : List Name) (name : Name)
    (member : name ∈ needed) :
    (locals.filter (fun d => needed.contains d.name)).find? (·.name == name) =
      locals.find? (·.name == name) := by
  rw [List.find?_filter]
  congr 1
  funext d
  by_cases same : d.name = name
  · simp [same,member]
  · simp [same]

theorem compact_params (fn : Function) : (Rewrite.compact fn).params = fn.params := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  rfl

theorem compact_results (fn : Function) : (Rewrite.compact fn).results = fn.results := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  rfl

theorem compact_locals_sublist (fn : Function) : (Rewrite.compact fn).locals.Sublist fn.locals := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  exact List.filter_sublist

theorem compact_lookup_value (fn : Function) (name : Name)
    (member : Param.value name ∈ fn.params) :
    (Rewrite.compact fn).locals.find? (·.name == name) = fn.locals.find? (·.name == name) := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  apply find_filter_names
  apply List.mem_append_right
  exact List.mem_flatMap.mpr ⟨.value name,member,List.mem_singleton_self _⟩

theorem scan_params (fn : Function) : (Rewrite.scanLocals fn).params = fn.params := by
  unfold Rewrite.scanLocals
  simp only [Id.run,Pure.pure,compact_params]

theorem scan_results (fn : Function) : (Rewrite.scanLocals fn).results = fn.results := by
  unfold Rewrite.scanLocals
  simp only [Id.run,Pure.pure,compact_results]

theorem scan_locals_sublist (fn : Function) : (Rewrite.scanLocals fn).locals.Sublist fn.locals := by
  unfold Rewrite.scanLocals
  dsimp only [Id.run,Pure.pure]
  exact (compact_locals_sublist _).trans (compact_locals_sublist _)

theorem scan_lookup_value (fn : Function) (name : Name)
    (member : Param.value name ∈ fn.params) :
    (Rewrite.scanLocals fn).locals.find? (·.name == name) = fn.locals.find? (·.name == name) := by
  unfold Rewrite.scanLocals
  dsimp only [Id.run,Pure.pure]
  rw [compact_lookup_value _ name (by simpa only [compact_params] using member)]
  exact compact_lookup_value _ name member

theorem entry_shape : EntryShape shapeProgram := by
  unfold EntryShape
  rw [entry_eq]
  change (match shapeProgram.function "lex_spans" with
    | .error _ => False
    | .ok fn => fn.params = LaserFragment.fn_935.params ∧
      fn.results = LaserFragment.fn_935.results ∧
      (fn.locals.find? (·.name == "n@4773")).map (·.ty) = some (.int .w64 .unsigned .size) ∧
      (fn.locals.find? (·.name == "tok_cap@4807")).map (·.ty) = some (.int .w64 .unsigned .size))
  rw [root_exact]
  simp only [shapeRoot,S4Shape.shapeRoot,scan_params,scan_results]
  have hn : Param.value "n@4773" ∈ LaserFragment.fn_935.params := by decide
  have hc : Param.value "tok_cap@4807" ∈ LaserFragment.fn_935.params := by decide
  rw [scan_lookup_value _ _ (by simpa only [scan_params] using hn),scan_lookup_value _ _ hn,
    scan_lookup_value _ _ (by simpa only [scan_params] using hc),scan_lookup_value _ _ hc]
  exact ⟨trivial,trivial,rfl,rfl⟩

#print axioms entry_shape
end S4Shape.V2
