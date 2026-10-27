import SInline.PureEmbed
import SInline.Arguments

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — instantiate the whole generic call construct with a pure source helper.
namespace SInline.Pure
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple

theorem single_call (p : Program) (a : EntryInput) (c : Config) (names buffers : Name → Name)
    (locals : List Local) (readonly targetReadonly : List Name) (stmt : Stmt) (dst : Name)
    (parameters borrowed result : Hoare.Symbolic.Env) (value : Value)
    (items : List Snapshots.Item)
    (injective : Function.Injective names)
    (declarations : ∀ n d, locals.find? (·.name == n) = some d →
      ∃ e, (c.frame.bindings.map (·.decl)).find? (·.name == names n) = some e ∧ e.ty = d.ty)
    (writable : ∀ n, n ∉ readonly → names n ∉ targetReadonly)
    (run : Hoare.Symbolic.exec locals readonly noLengths (parameters++borrowed) stmt = .ok (result,some [value]))
    (supported : Cps.supported 1 (Alpha.statement names buffers stmt))
    (destination : ∃ decl, (c.frame.bindings.map (·.decl)).find? (·.name == dst) = some decl ∧
      decl.ty.accepts value = true) (resultWritable : dst ∉ targetReadonly)
    (fresh : ∀ i ∈ items, ∀ n ∈ ReadSupport.used i.expression, n ∉ items.map (·.name))
    (unique : (items.map (·.name)).Nodup)
    (values : ∀ i ∈ items, Showcase.FragmentV1.eval c.frame c.state i.expression = .ok i.value)
    (typed : ∀ i ∈ items, ∃ binding, c.frame.binding i.name = .ok binding ∧ binding.decl.ty.accepts i.value = true)
    (parameterValues : items.map (fun i => (i.name,i.value)) = Alpha.renameEnv names parameters)
    (borrowedFresh : ∀ pair ∈ Alpha.renameEnv names borrowed, pair.1 ∉ items.map (·.name))
    (borrowedInputs : Inputs c (Alpha.renameEnv names borrowed))
    (protectedFresh : ∀ n ∈ targetReadonly, n ∉ items.map (·.name))
    (distinct : CellDistinct c.frame) :
    ∃ final, Checked p a (callCode items (_root_.returnsTo [dst] (Alpha.statement names buffers stmt) .skip))
        c .normal [] final ∧ final.frame = c.frame ∧
      LocalEffect c.frame targetReadonly c.state final.state ∧ final.frame.read final.state dst = .ok value := by
  have mapping := Alpha.executionMap (names := names) (buffers := buffers) (lengths := noLengths) (targetLengths := noLengths) (atom := atom) (targetAtom := atom) (model := Eq)
    injective (fun _ => Sound.refl _) declarations writable
    (fun s t stmt s' out related run => atomic_map names buffers s t related run)
  obtain ⟨decl,found,accepted⟩ := destination
  have results : ∀ after : Hoare.Symbolic.Env × Unit, Alpha.TrackedRelation names Eq (result,()) after →
      ∃ env, Cps.writeResults (c.frame.bindings.map (·.decl)) targetReadonly after.1 [dst] [value] = .ok env := by
    intro after _
    refine ⟨(dst,value)::after.1,?_⟩
    simp only [Cps.writeResults,found,Option.toExcept,Bind.bind,Except.bind,resultWritable,
      accepted,↓reduceIte]
  have entry : ∀ d : Config, d.frame = c.frame →
      (∀ i ∈ items, d.frame.read d.state i.name = .ok i.value) →
      (∀ n, n ∉ items.map (·.name) → d.frame.read d.state n = c.frame.read c.state n) →
      d.state.mem = c.state.mem → d.state.initialized = c.state.initialized →
      d.state.accesses = c.state.accesses → LocalEffect c.frame [] c.state d.state →
      ∃ prepared, Alpha.TrackedRelation names Eq (parameters++borrowed,()) prepared ∧
        Agrees d.frame d.state prepared.1 ∧ Relation c targetReadonly d.frame d.state prepared.2 ∧
        ∀ n, Sound (noLengths n) (Showcase.FragmentV1.eval d.frame d.state (.len n)) := by
    intro d frame assigned kept _memory _initialized _accesses effect
    refine ⟨(Alpha.renameEnv names (parameters++borrowed),()),
      ⟨Alpha.renameEnv_related names injective _,rfl⟩,?_,⟨frame,?_⟩,noLengths_sound _ _⟩
    · intro n v read
      have inputs := Arguments.inputs_after c d items _ _ assigned kept parameterValues borrowedFresh borrowedInputs
      apply (Simple.agrees_of_inputs inputs) n v
      simpa only [Alpha.renameEnv,List.map_append] using read
    · exact ⟨effect.1,effect.2.1,effect.2.2.1,effect.2.2.2.1,effect.2.2.2.2.1,
        fun n hn => by simpa only [frame] using kept n (protectedFresh n hn)⟩
  obtain ⟨after,env,final,related,assigned,checked,frame,model,agree⟩ := call_substitution mapping stmt [dst]
    (parameters++borrowed,()) (result,()) [value] (execution locals readonly noLengths stmt _ result (some [value]) run)
    (by simp) supported (by intro env stmt env' values h; cases h) results p a c
    (Relation c targetReadonly) (realization p a c targetReadonly noLengths) rfl distinct
    items fresh unique values typed entry
  have envEq : env = (dst,value)::after.1 := by
    simpa only [Cps.writeResults,found,Option.toExcept,Bind.bind,Except.bind,resultWritable,
      accepted,↓reduceIte,Except.ok.injEq] using assigned.symm
  subst env
  exact ⟨final,checked,frame,model.2,agree _ _ (Alpha.read_cons_same _ _ _)⟩

#print axioms single_call
end SInline.Pure
