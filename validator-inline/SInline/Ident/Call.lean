import SInline.Ident.LoopAlpha
import SInline.Arguments

-- @ref LLP 0002.003#118-s4-the-route — the identifier site's snapshots, local loop and result assignment instantiate the generic call rule.
namespace SInline.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.IdentProof
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def items (start limit : Nat) : List Snapshots.Item :=
  Arguments.bindValues Sites.ident00Plan.snapshots [u64 start,u64 limit]

private theorem parameter_types (start limit : Nat) : ∀ pair ∈ parameters start limit,
    ∃ decl ∈ S4Shape.V2.IdentProof.identLocals, decl.name = pair.1 ∧ decl.ty.accepts pair.2 = true := by
  intro pair member
  simp only [parameters,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl
  · exact ⟨S4Shape.V2.IdentProof.identLocals[0],by simp [S4Shape.V2.IdentProof.identLocals],rfl,rfl⟩
  · exact ⟨S4Shape.V2.IdentProof.identLocals[1],by simp [S4Shape.V2.IdentProof.identLocals],rfl,rfl⟩

private theorem item_names (start limit : Nat) : (items start limit).map (·.name) = Sites.ident00Plan.snapshots.map Prod.fst :=
  Arguments.bind_names _ _ rfl

private theorem item_values (start limit : Nat) :
    (items start limit).map (fun i => (i.name,i.value)) = Alpha.renameEnv names (parameters start limit) := by
  rw [items,Arguments.bind_values]
  rfl

theorem inline_call_to (a : EntryInput) (caller : Config) (start limit result : Nat)
    (context : RangeContext a caller) (lower : start ≤ limit) (upper : limit ≤ a.n)
    (arguments : ∀ item ∈ items start limit,
      Showcase.FragmentV1.eval caller.frame caller.state item.expression = .ok item.value)
    (stop : FirstStop (fun i => identAdmit a caller.state.mem i limit) start limit result) :
    ∃ final, Checked inlineProgram a Sites.ident00.expanded caller .normal [] final ∧
      final.frame = caller.frame ∧ AllocReadEffect callerReadonly caller.frame caller.state final.state ∧
      final.frame.read final.state "$callResult71" = .ok (u64 result) := by
  have declarations := Sites.declarations_of_types _ _ _ types
  have mapping : Alpha.ExecutionMap names id S4Shape.V2.IdentProof.identLocals identLocals
      S4Shape.V2.IdentProof.rangeProtected rangeProtected noLengths (sourceLengths a)
      (sourceAtom start limit result) (targetAtom start limit result) (Alpha.TrackedRelation names Eq) :=
    Alpha.executionMap Sites.ident00_names (by intro n v impossible; cases impossible) declarations writable
      (fun s t stmt s' out paired run => loop_alpha start limit result s t paired run)
  have destination : ∃ decl, identLocals.find? (·.name == "$callResult71") = some decl ∧
      decl.ty.accepts (u64 result) = true := by
    exact ⟨⟨"$callResult71",.int .w64 .unsigned .size,"$callResult71"⟩,rfl,rfl⟩
  obtain ⟨destDecl,destFound,destTyped⟩ := destination
  have resultWritable : "$callResult71" ∉ rangeProtected := by decide +kernel
  have results : ∀ after : Hoare.Symbolic.Env × Unit,
      Alpha.TrackedRelation names Eq (S4Shape.V2.IdentProof.rangeEnv start limit result,()) after →
      ∃ env, Cps.writeResults identLocals rangeProtected after.1 ["$callResult71"] [u64 result] = .ok env := by
    intro after _
    refine ⟨("$callResult71",u64 result)::after.1,?_⟩
    simp only [Cps.writeResults,destFound,Option.toExcept,Bind.bind,Except.bind,resultWritable,destTyped,↓reduceIte]
  have entry : ∀ d : Config, d.frame = caller.frame →
      (∀ i ∈ items start limit, d.frame.read d.state i.name = .ok i.value) →
      (∀ n, n ∉ (items start limit).map (·.name) → d.frame.read d.state n = caller.frame.read caller.state n) →
      d.state.mem = caller.state.mem → d.state.initialized = caller.state.initialized →
      d.state.accesses = caller.state.accesses → LocalEffect caller.frame [] caller.state d.state →
      ∃ prepared, Alpha.TrackedRelation names Eq (parameters start limit,()) prepared ∧
        Agrees d.frame d.state prepared.1 ∧ Model caller d.frame d.state prepared.2 ∧
        ∀ n, Sound (sourceLengths a n) (Showcase.FragmentV1.eval d.frame d.state (.len n)) := by
    intro d frame assigned kept _memory _initialized _accesses effect
    have protectedFresh : ∀ n ∈ callerReadonly, n ∉ (items start limit).map (·.name) := by
      rw [item_names]
      decide +kernel
    have effectReadonly : LocalEffect caller.frame callerReadonly caller.state d.state :=
      ⟨effect.1,effect.2.1,effect.2.2.1,effect.2.2.2.1,effect.2.2.2.2.1,
        fun n hn => by simpa only [frame] using kept n (protectedFresh n hn)⟩
    have ready := Arguments.inputs_after caller d (items start limit) _ [] assigned kept (item_values start limit)
      (by simp) (by simp [Inputs])
    refine ⟨(Alpha.renameEnv names (parameters start limit),()),
      ⟨Alpha.renameEnv_related names Sites.ident00_names _,rfl⟩,?_,⟨frame,AllocReadEffect.localUpdate effectReadonly⟩,?_⟩
    · exact Simple.agrees_of_inputs (by simpa only [List.append_nil] using ready)
    · simpa only [Showcase.FragmentV1.eval,frame] using Primitive.v_source_lengths context.source
  have snapshotCode : Sites.ident00.expanded = callCode (items start limit)
      (_root_.returnsTo ["$callResult71"] (Alpha.statement names id S4Shape.V2.shapeIdent.body) .skip) := by
    rw [Sites.ident00_expansion]
    exact Arguments.code_with Sites.ident00Plan.snapshots [u64 start,u64 limit]
      (_root_.returnsTo ["$callResult71"] (Alpha.statement names id S4Shape.V2.shapeIdent.body) .skip) rfl
  rw [snapshotCode]
  obtain ⟨after,env,final,related,assigned,checked,frame,model,agree⟩ := call_substitution mapping
    S4Shape.V2.shapeIdent.body ["$callResult71"] (parameters start limit,())
    (S4Shape.V2.IdentProof.rangeEnv start limit result,()) [u64 result] (source_execution start limit result)
    (by simp) Sites.ident00_returns (fun env stmt env' vs => loopAtom_noReturn _ _ _ _ _ _ _ env env' stmt vs) results inlineProgram a caller
    (Model caller) (loop_realization a caller start limit result context lower upper stop) context.shape context.distinct
    (items start limit)
    (fun item member n hn => by rw [item_names]; exact Sites.ident00_snapshots_fresh _ (Arguments.member_pair member) n hn)
    (by rw [item_names]; exact Sites.ident00_snapshots_unique) arguments
    (Arguments.typed_from_parameters _ _ _ _ _ _ context.shape (item_values start limit) (parameter_types start limit) types) entry
  have envEq : env = ("$callResult71",u64 result)::after.1 := by
    simpa only [Cps.writeResults,destFound,Option.toExcept,Bind.bind,Except.bind,resultWritable,destTyped,
      ↓reduceIte,Except.ok.injEq] using assigned.symm
  subst env
  exact ⟨final,checked,frame,model.effects,agree _ _ (Alpha.read_cons_same _ _ _)⟩

theorem inline_call (a : EntryInput) (caller : Config) (start limit : Nat)
    (context : RangeContext a caller) (lower : start ≤ limit) (upper : limit ≤ a.n)
    (arguments : ∀ item ∈ items start limit,
      Showcase.FragmentV1.eval caller.frame caller.state item.expression = .ok item.value) :
    ∃ final result, Checked inlineProgram a Sites.ident00.expanded caller .normal [] final ∧
      final.frame = caller.frame ∧ AllocReadEffect callerReadonly caller.frame caller.state final.state ∧
      final.frame.read final.state "$callResult71" = .ok (u64 result) ∧
      FirstStop (fun i => identAdmit a caller.state.mem i limit) start limit result := by
  obtain ⟨result,stop⟩ := first_stop_exists (fun i => identAdmit a caller.state.mem i limit) start limit lower
    (by simp [identAdmit])
  obtain ⟨final,checked,frame,effect,read⟩ := inline_call_to a caller start limit result context lower upper arguments stop
  exact ⟨final,result,checked,frame,effect,read,stop⟩

#print axioms inline_call
end SInline.Ident
