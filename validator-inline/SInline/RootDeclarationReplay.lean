import SInline.RootDeclarationRuns

-- @ref LLP 0002.003#118-s4-the-route — close the literal V2 declaration call using the frozen scalar helper and live root restoration.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit Snapshot Structural
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem declaration_direct (a : EntryInput) (s : LexState) (count base begin finish : Nat)
    (c d : Config) (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (argsF : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (argsV : Inputs d (declArgsEnv begin finish))
    (todoF : c.todo = .stmt declarationCall :: restF) (todoV : d.todo = .stmt callV :: restV) :
    ∃ t u, Nonempty (S4Shape.Callee.Prefix lexerS3 a c t) ∧
      Nonempty (S4Shape.Callee.Prefix inlineProgram a d u) ∧ CallPost a s count base c d t u ∧
      t.todo = restF ∧ u.todo = restV := by
  obtain ⟨setup⟩ := declaration_setup a s count base begin finish c d ordered bound current pair liveV argsF argsV todoF todoV
  obtain ⟨result,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,memory⟩ := declaration_runs setup
  obtain ⟨resumedF,resumedV,⟨pathF⟩,⟨pathV⟩,parentF,parentV,resultF,resultV,readsF,readsV,public_,tailF,tailV⟩ :=
    ScalarPair.scalar_pair setup current.2.1 liveV
      (by decide +kernel) (by decide +kernel) (by decide +kernel) (by decide +kernel) (by rfl) (by rfl) rfl rfl (by rfl)
      (localF := ⟨"$callResult123",.bool,"$callResult123"⟩)
      (localV := ⟨"$callResult123",.bool,"$callResult123"⟩)
      rfl rfl rfl rfl (by decide +kernel) (by decide +kernel)
      runF runV safeF safeV immutableF immutableV effectF effectV memory
  obtain ⟨currentAfter,paired⟩ := RootScalarResources.scalar_state current pair liveV parentF parentV pathF.immutable public_ readsF readsV
    (by simp [Stages.readNames,Stages.coreNames,Stages.lineNames]) (by simp [stateKeep,LexState.names])
  have keepsF : Keeps keep c resumedF := by
    intro name member
    exact readsF name (by intro eq; subst name; simpa [keep] using member)
  have keepsV : Keeps keep d resumedV := by
    intro name member
    exact readsV name (by intro eq; subst name; simpa [keep] using member)
  have restF' := (List.cons.inj (setup.frozen.todo.symm.trans todoF)).2
  have restV' := (List.cons.inj (setup.variant.todo.symm.trans todoV)).2
  refine ⟨resumedF,resumedV,⟨pathF⟩,⟨pathV⟩,?_,tailF.trans restF',tailV.trans restV'⟩
  refine ⟨result,parentF,parentV,currentAfter,paired,keepsF,keepsV,?_,?_⟩
  · intro nv member; have eq := List.mem_singleton.mp member; subst nv; exact resultF
  · intro nv member; have eq := List.mem_singleton.mp member; subst nv; exact resultV

 theorem call_pair_direct (a : EntryInput) (c d : Config) (s : LexState) (count begin finish : Nat)
    (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (argsF : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (argsV : Inputs d (declArgsEnv begin finish)) :
    ∃ t u, Checked lexerS3 a declarationCall c .normal [] t ∧ Checked inlineProgram a callV d .normal [] u ∧
      CallPost a s count base c d t u := by
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,after,tailF,tailV⟩ := declaration_direct a s count base begin finish
    {c with todo := .stmt declarationCall :: c.todo} {d with todo := .stmt callV :: d.todo}
    (current_todo current _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) ordered bound argsF argsV rfl rfl
  obtain ⟨b,effectF,effectV,currentF,paired,keepF,keepV,resultF,resultV⟩ := after
  exact ⟨t,u,⟨pathF.count,.normal pathF.steps tailF effectF.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV effectV.2.1,pathV.safe,pathV.immutable⟩,
    b,effectF,effectV,currentF,paired,keepF,keepV,resultF,resultV⟩

#print axioms declaration_direct
#print axioms call_pair_direct
end SInline.RootDeclaration
