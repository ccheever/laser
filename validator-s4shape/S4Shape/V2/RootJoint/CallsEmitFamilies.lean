import S4Shape.V2.RootJoint.CallsEmitPair

-- @ref LLP 0002.003#118-s4-the-route — direct kind-6/7/8 root calls preserve the existing postconditions without mapping dead caller cells.
namespace S4Shape.V2.RootJoint.CallsEmitFamilies
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.Structural RootSplit.Snapshot RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def Resumed (a : EntryInput) (c d : Config) (post : Config → Config → Prop)
    (restF restV : List Task) : Prop := ∃ t u,
  Path a c t ∧ VariantPath a shapeRoot (rootWrites a) [] d u ∧ post t u ∧ t.todo = restF ∧ u.todo = restV

theorem state_inputs (current : Current a c s count) (pair : Stages.StatePair a stage c d)
    (core : ∀ name ∈ Stages.coreNames, name ∈ Stages.readNames stage) : Inputs d (s.values "s@5117") := by
  intro nv member
  have named : nv.1 ∈ Stages.coreNames := by
    simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp [Stages.coreNames]
  rw [←pair.reads nv.1 (core _ named)]
  exact current.2.2.2.2.1 nv (List.mem_append_left _ member)

theorem local_safe {c : Config} {name : Name} {value : Value} (read : c.frame.read c.state name = .ok value) :
    ∃ roots, Showcase.FragmentV1.reads c.frame (.local name) = .ok roots ∧ overlap roots [.region "toks"] = false := by
  obtain ⟨b,binding⟩ : ∃ b, c.frame.binding name = .ok b := by
    cases found : c.frame.binding name with
    | error msg => simp [Frame.read,found,Bind.bind,Except.bind] at read
    | ok b => exact ⟨b,rfl⟩
  exact ⟨[.scalar b.root],by simp [Showcase.FragmentV1.reads,binding,Bind.bind,Except.bind,Pure.pure,Except.pure],rfl⟩

theorem literal_safe {frame : Frame} {value : Value} :
    ∃ roots, Showcase.FragmentV1.reads frame (.lit value) = .ok roots ∧ overlap roots [.region "toks"] = false :=
  ⟨[],rfl,rfl⟩

theorem base_emit (a : EntryInput) (c d : Config) (s : LexState) (count kind : Nat)
    (name0 name1 name2 name3 : Name) (site : Site)
    (current : Current a c s count) (credit : Credit a s.ntok 1) (kindBound : kind ≤ 41)
    (pair : Stages.StatePair a stage c d)
    (core : ∀ name ∈ Stages.coreNames, name ∈ Stages.readNames stage)
    (arguments : Inputs c [(name0,u32 kind),(name1,u64 s.base),(name2,u64 s.base),(name3,u64 1)])
    (todoF : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local name0),.value (.local name1),
      .value (.local name2),.value (.local name3),.inout (LexState.names "s@5117")] site) :: restF)
    (todoV : d.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.lit (u32 kind)),.value (.local "s@5117.base"),
      .value (.local "s@5117.base"),.value (.lit (u64 1)),.inout (LexState.names "s@5117")] site) :: restV) :
    ∃ t u, Path a c t ∧ VariantPath a shapeRoot (rootWrites a) [] d u ∧
      Current a t (Structural.emitted s) count ∧ Stages.StatePair a stage t u ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ∧
      Effect shapeRoot d u (rootWrites a) ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      (∀ name, name ≠ "s@5117.ntok" → u.frame.read u.state name = d.frame.read d.state name) ∧
      t.todo = restF ∧ u.todo = restV := by
  have stateV := state_inputs current pair core
  have baseV := stateV ("s@5117.base",u64 s.base) (by simp [LexState.values])
  have bounds : S4Shape.EmitProof.EmitBounds a s kind s.base s.base 1 1 :=
    ⟨current.1.1.1.1,current.1.1.1.2.2.1,current.2.2.2.1,credit,kindBound,Nat.le_refl _,
      current.2.2.2.1.2.2.2.2.1,by decide,by omega,fun _ => Nat.le_refl _⟩
  exact CallsEmitPair.call a c d s count current pair name0 name1 name2 name3
    (.lit (u32 kind)) (.local "s@5117.base") (.local "s@5117.base") (.lit (u64 1)) site
    kind s.base s.base 1 1 bounds stateV arguments rfl baseV baseV rfl
    literal_safe (local_safe baseV) (local_safe baseV) literal_safe todoF todoV

theorem declaration_emit (a : EntryInput) (c d : Config) (s : LexState) (count paid base : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) (pair : Stages.StatePair a (.lineTail base) c d)
    (arguments : Inputs c [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
      ("$callArgument164",u64 s.base),("$callArgument165",u64 1)])
    (todoF : c.todo = .stmt fbCall :: restF)
    (todoV : d.todo = .stmt SnapshotCopy.Declaration.fallbackCall :: restV) :
    Resumed a c d (SnapshotCopy.Declaration.EmitPost a s count paid base c d) restF restV := by
  obtain ⟨t,u,pathF,pathV,after,paired,effectF,effectV,keepF,keepV,tailF,tailV⟩ :=
    base_emit a c d s count 6 "$callArgument162" "$callArgument163" "$callArgument164" "$callArgument165"
      ⟨"lexer.lsr",239,9,[]⟩ current credit (by decide) pair
      (by intro name member; exact List.mem_append_left _ member) arguments todoF todoV
  have afterStack := stack_after_token current.1 effectF after.2.2.2.2.2.1.1 stack
  refine ⟨t,u,pathF,pathV,?_,tailF,tailV⟩
  refine ⟨pathF.effect,effectV,after,afterStack,paired,?_,?_⟩
  · intro name member
    exact keepF name (by simpa using (List.mem_filter.mp member).2)
  · intro name member
    exact keepV name (by simpa using (List.mem_filter.mp member).2)

/-- The target code inputs are necessary: the original afterSnapshot state
relation does not include refusal or bad_col, and emit preserves both reads. -/
theorem push_emit (a : EntryInput) (c d : Config) (s : LexState) (count base : Nat)
    (current : Current a c s count) (credit : Credit a s.ntok 1)
    (pair : Stages.StatePair a (.afterSnapshot base) c d)
    (arguments : Inputs c [("$callArgument196",u32 7),("$callArgument197",u64 s.base),
      ("$callArgument198",u64 s.base),("$callArgument199",u64 1)])
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt pushCall :: restF)
    (todoV : d.todo = .stmt Indentation.ChangeCode.pushCall :: restV) :
    Resumed a c d (Indentation.PushEmit.Post a s count base c d) restF restV := by
  obtain ⟨t,u,pathF,pathV,after,paired,effectF,effectV,keepF,keepV,tailF,tailV⟩ :=
    base_emit a c d s count 7 "$callArgument196" "$callArgument197" "$callArgument198" "$callArgument199"
      ⟨"lexer.lsr",257,9,[]⟩ current credit (by decide) pair
      (by intro name member; exact List.mem_append_left _ (List.mem_append_left _ member)) arguments todoF todoV
  have codes : Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    rw [keepV nv.1 (by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl <;> decide)]
    exact codesV nv member
  exact ⟨t,u,pathF,pathV,⟨after,paired,effectF,effectV,codes,keepF⟩,tailF,tailV⟩

theorem dedent_emit (a : EntryInput) (c d : Config) (s : LexState) (count base : Nat)
    (current : Current a c s count) (credit : Credit a s.ntok 1)
    (pair : Stages.StatePair a (.afterSnapshot base) c d)
    (arguments : Inputs c [("$callArgument244",u32 8),("$callArgument245",u64 s.base),
      ("$callArgument246",u64 s.base),("$callArgument247",u64 1)])
    (todoF : c.todo = .stmt dedentCall :: restF)
    (todoV : d.todo = .stmt Indentation.Dedent.callV :: restV) :
    Resumed a c d (Indentation.Dedent.Post a s count base c d) restF restV := by
  obtain ⟨t,u,pathF,pathV,after,paired,effectF,effectV,keepF,keepV,tailF,tailV⟩ :=
    base_emit a c d s count 8 "$callArgument244" "$callArgument245" "$callArgument246" "$callArgument247"
      ⟨"lexer.lsr",272,13,[]⟩ current credit (by decide) pair
      (by intro name member; exact List.mem_append_left _ (List.mem_append_left _ member)) arguments todoF todoV
  exact ⟨t,u,pathF,pathV,⟨after,paired,effectF,effectV,keepF,keepV⟩,tailF,tailV⟩

#print axioms declaration_emit
#print axioms push_emit
#print axioms dedent_emit
end S4Shape.V2.RootJoint.CallsEmitFamilies
