import SInline.EmitCertificates
import SInline.EmitConstruct
import SInline.Arguments

/-!
[inferred] The complete target call replacement, including its actual argument
snapshot prefix, preserved inout cells and return into the caller continuation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose the generic construct once, then use seven finite site certificates.
-/
namespace SInline.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof

def emitValueInputs (kind begin finish col : Nat) : Hoare.Symbolic.Env :=
  [("kind@937",u32 kind),("begin@948",u64 begin),("end@961",u64 finish),("col@972",u64 col)]

def emitSnapshotItems (p : Plan) (kind begin finish col : Nat) : List Snapshots.Item :=
  Arguments.bindValues p.snapshots [u32 kind,u64 begin,u64 finish,u64 col]

private theorem parameter_types (kind begin finish col : Nat) :
    ∀ pair ∈ emitValueInputs kind begin finish col,
      ∃ decl ∈ flatLocals, decl.name = pair.1 ∧ decl.ty.accepts pair.2 = true := by
  intro pair member
  simp only [emitValueInputs,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl
  · exact ⟨flatLocals[0],by simp [flatLocals,LaserFragment.fn_933],rfl,rfl⟩
  · exact ⟨flatLocals[1],by simp [flatLocals,LaserFragment.fn_933],rfl,rfl⟩
  · exact ⟨flatLocals[2],by simp [flatLocals,LaserFragment.fn_933],rfl,rfl⟩
  · exact ⟨flatLocals[3],by simp [flatLocals,LaserFragment.fn_933],rfl,rfl⟩

private theorem item_values (site : Call) (cert : EmitCertificate site) (kind begin finish col : Nat) :
    (emitSnapshotItems cert.expansion kind begin finish col).map (fun i => (i.name,i.value)) =
      Alpha.renameEnv cert.expansion.name (emitValueInputs kind begin finish col) := by
  rw [emitSnapshotItems,Arguments.bind_values,cert.snapshotOrder]
  rfl

private theorem item_names (site : Call) (cert : EmitCertificate site) (kind begin finish col : Nat) :
    (emitSnapshotItems cert.expansion kind begin finish col).map (·.name) = cert.expansion.snapshots.map Prod.fst :=
  Arguments.bind_names _ _ (by simpa only [List.length_cons,List.length_nil] using cert.snapshotLength)

/-- Entry facts mention only the actual caller's original argument expressions,
the borrowed state values, descriptors and ordinary declaration/cell shape.
No cloned value parameter is assumed initialized before snapshot setup. -/
theorem emit_call_with_resources (site : Call) (cert : EmitCertificate site)
    (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (shape : c.frame.bindings.map (·.decl) = (targetFunction site).locals)
    (distinct : CellDistinct c.frame)
    (stateInputs : Inputs c (Alpha.renameEnv cert.expansion.name (s.values "s@989")))
    (arguments : ∀ item ∈ emitSnapshotItems cert.expansion kind begin finish col,
      Showcase.FragmentV1.eval c.frame c.state item.expression = .ok item.value)
    (lookup : StoreLookupSound inlineProgram a c.frame (tokenLookup a))
    (lengths : ∀ n, Sound (tokenLengths a n) (Showcase.FragmentV1.eval c.frame c.state (.len n)))
    (bounds : EmitBounds a s kind begin finish col available) :
    ∃ final, Checked inlineProgram a site.expanded c .normal [] final ∧ final.frame = c.frame ∧
      (∀ n ∈ protectedCaller site cert.expansion, final.frame.read final.state n = c.frame.read c.state n) ∧
      final.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      final.state.initialized = (flatModel a c.state s kind begin finish col).initialized ∧
      final.state.accesses = (flatModel a c.state s kind begin finish col).accesses ∧
      Inputs final (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989" |>.map
        fun (n,v) => (cert.expansion.name n,v)) ∧
      StoreRelation c (protectedCaller site cert.expansion) final.frame final.state (flatModel a c.state s kind begin finish col) := by
  let items := emitSnapshotItems cert.expansion kind begin finish col
  have names : items.map (·.name) = cert.expansion.snapshots.map Prod.fst := item_names site cert _ _ _ _
  have parameters : items.map (fun i => (i.name,i.value)) =
      Alpha.renameEnv cert.expansion.name (emitValueInputs kind begin finish col) := item_values site cert _ _ _ _
  have typed := Arguments.typed_from_parameters _ _ _ _ _ _ shape parameters
    (parameter_types kind begin finish col) cert.types
  have stateFresh : ∀ pair ∈ Alpha.renameEnv cert.expansion.name (s.values "s@989"),
      pair.1 ∉ items.map (·.name) := by
    intro pair member
    obtain ⟨⟨n,v⟩,sourceMember,equal⟩ := List.mem_map.mp member
    have named : n ∈ LexState.names "s@989" := by
      have named : n ∈ (s.values "s@989").map Prod.fst := List.mem_map.mpr ⟨(n,v),sourceMember,rfl⟩
      exact named
    rw [←equal,names]
    exact cert.stateSeparate n named
  have protectedFresh : ∀ n ∈ protectedCaller site cert.expansion, n ∉ items.map (·.name) := by
    intro n member inside
    rw [names] at inside
    obtain ⟨pair,pairMember,pairName⟩ := List.mem_map.mp inside
    exact cert.protectedSeparate pair pairMember (pairName ▸ member)
  have code : cert.expansion.body = Alpha.statement cert.expansion.name id flatCode := by
    unfold Plan.body
    rw [cert.sourceBody,cert.buffers]
  have expanded : site.expanded = callCode items
      (_root_.returnsTo [] (Alpha.statement cert.expansion.name id flatCode) .skip) := by
    rw [cert.expanded,Plan.code,cert.noResults,code]
    exact Arguments.code_with cert.expansion.snapshots [u32 kind,u64 begin,u64 finish,u64 col]
      (_root_.returnsTo [] (Alpha.statement cert.expansion.name id flatCode) .skip)
      (by simpa only [List.length_cons,List.length_nil] using cert.snapshotLength)
  rw [expanded]
  have declarations := declarations_of_types flatLocals (targetFunction site).locals cert.expansion.name cert.types
  rw [←shape] at declarations
  exact Emit.with_snapshots inlineProgram a c cert.expansion.name s kind begin finish col available
    (protectedCaller site cert.expansion) cert.injective cert.writable declarations distinct items
    (fun item member n hn => by rw [names]; exact cert.snapshotFresh _ (Arguments.member_pair member) n hn)
    (by rw [names]; exact cert.snapshotUnique) arguments typed parameters stateFresh stateInputs protectedFresh
    lookup lengths bounds


 theorem emit_call_replacement (site : Call) (cert : EmitCertificate site)
    (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (shape : c.frame.bindings.map (·.decl) = (targetFunction site).locals)
    (distinct : CellDistinct c.frame)
    (stateInputs : Inputs c (Alpha.renameEnv cert.expansion.name (s.values "s@989")))
    (arguments : ∀ item ∈ emitSnapshotItems cert.expansion kind begin finish col,
      Showcase.FragmentV1.eval c.frame c.state item.expression = .ok item.value)
    (tokens : Tokens a c) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ final, Checked inlineProgram a site.expanded c .normal [] final ∧ final.frame = c.frame ∧
      (∀ n ∈ protectedCaller site cert.expansion, final.frame.read final.state n = c.frame.read c.state n) ∧
      final.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      final.state.initialized = (flatModel a c.state s kind begin finish col).initialized ∧
      final.state.accesses = (flatModel a c.state s kind begin finish col).accesses ∧
      Inputs final (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989" |>.map
        fun (n,v) => (cert.expansion.name n,v)) ∧
      StoreRelation c (protectedCaller site cert.expansion) final.frame final.state (flatModel a c.state s kind begin finish col) :=
  emit_call_with_resources site cert a c s kind begin finish col available shape distinct stateInputs arguments
    (store_lookup_inline a c tokens) (token_lengths tokens) bounds

#print axioms emit_call_with_resources
#print axioms emit_call_replacement
end SInline.Sites
