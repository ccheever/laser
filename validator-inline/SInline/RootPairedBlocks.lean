import SInline.RootEofPair

-- @ref LLP 0002.003#118-s4-the-route — compose separately sized concrete literal/frozen blocks; no transformation checker.
namespace SInline.RootPairedBlocks
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory
set_option maxHeartbeats 2000000

def Stable (rel : Config → Config → Prop) : Prop :=
  ∀ c d tasksF tasksV, rel c d → rel {c with todo := tasksF} {d with todo := tasksV}

def Block (a : EntryInput) (stmtF stmtV : Stmt) (pre post : Config → Config → Prop) : Prop :=
  ∀ c d, pre c d → ∃ t u,
    Nonempty (FrozenEmit.SourcePrefix (rootWrites a) {c with todo := .stmt stmtF :: c.todo} t) ∧
    Nonempty (RootPath.Prefix (rootWrites a) {d with todo := .stmt stmtV :: d.todo} u) ∧
    post t u ∧ t.todo = c.todo ∧ u.todo = d.todo

def source_trans (first : FrozenEmit.SourcePrefix allowed c d)
    (second : FrozenEmit.SourcePrefix allowed d e) : FrozenEmit.SourcePrefix allowed c e :=
  ⟨first.count+second.count,first.path.trans second.path,first.bytes.trans second.bytes⟩

noncomputable def variant_seq (c middle t : Config) (left right : Stmt)
    (first : Checked inlineProgram a left {c with todo := .stmt right :: c.todo} .normal [] middle)
    (firstBytes : Hoare.ByteEffect allowed c.state middle.state)
    (second : RootPath.Prefix allowed {middle with todo := .stmt right :: c.todo} t) :
    RootPath.Prefix allowed {c with todo := .stmt (.seq left right) :: c.todo} t := by
  have todo : middle.todo = .stmt right :: c.todo := by cases first.segment <;> assumption
  have rest : Steps inlineProgram second.count middle t := by
    simpa only [Split.restore_todo todo] using second.path
  exact ⟨first.count+1+second.count,(Steps.cons (step_seq inlineProgram c left right) first.segment.path).trans rest,
    firstBytes.trans second.bytes⟩

noncomputable def source_seq (c middle t : Config) (left right : Stmt)
    (first : Checked lexerS3 a left {c with todo := .stmt right :: c.todo} .normal [] middle)
    (firstBytes : Hoare.ByteEffect allowed c.state middle.state)
    (second : FrozenEmit.SourcePrefix allowed {middle with todo := .stmt right :: c.todo} t) :
    FrozenEmit.SourcePrefix allowed {c with todo := .stmt (.seq left right) :: c.todo} t := by
  have todo : middle.todo = .stmt right :: c.todo := by cases first.segment <;> assumption
  have rest : Steps lexerS3 second.count middle t := by
    simpa only [Split.restore_todo todo] using second.path
  exact ⟨first.count+1+second.count,(Steps.cons (step_seq lexerS3 c left right) first.segment.path).trans rest,
    firstBytes.trans second.bytes⟩

def variant_seq_prefix (c middle t : Config) (left right : Stmt)
    (first : RootPath.Prefix allowed {c with todo := .stmt left :: .stmt right :: c.todo} middle)
    (todo : middle.todo = .stmt right :: c.todo)
    (second : RootPath.Prefix allowed {middle with todo := .stmt right :: c.todo} t) :
    RootPath.Prefix allowed {c with todo := .stmt (.seq left right) :: c.todo} t := by
  have rest : Steps inlineProgram second.count middle t := by
    simpa only [Split.restore_todo todo] using second.path
  exact ⟨first.count+1+second.count,(Steps.cons (step_seq inlineProgram c left right) first.path).trans rest,
    first.bytes.trans second.bytes⟩

theorem consequence (block : Block a stmtF stmtV pre post)
    (weaken : ∀ c d, pre' c d → pre c d)
    (strengthen : ∀ c d, post c d → post' c d) : Block a stmtF stmtV pre' post' := by
  intro c d h
  obtain ⟨t,u,pathF,pathV,after,tailF,tailV⟩ := block c d (weaken c d h)
  exact ⟨t,u,pathF,pathV,strengthen t u after,tailF,tailV⟩

theorem seq (first : Block a leftF leftV pre middle) (second : Block a rightF rightV middle post)
    (preStable : Stable pre) (middleStable : Stable middle) :
    Block a (.seq leftF rightF) (.seq leftV rightV) pre post := by
  intro c d h
  obtain ⟨p,q,⟨pathF⟩,⟨pathV⟩,mid,tailF,tailV⟩ := first
    {c with todo := .stmt rightF :: c.todo} {d with todo := .stmt rightV :: d.todo}
    (preStable c d _ _ h)
  obtain ⟨t,u,⟨restF⟩,⟨restV⟩,after,lastF,lastV⟩ := second
    {p with todo := c.todo} {q with todo := d.todo} (middleStable p q _ _ mid)
  have restoreF : {p with todo := .stmt rightF :: c.todo} = p := Split.restore_todo tailF
  have restoreV : {q with todo := .stmt rightV :: d.todo} = q := Split.restore_todo tailV
  have wholeF : Steps lexerS3 (pathF.count+1+restF.count)
      {c with todo := .stmt (.seq leftF rightF) :: c.todo} t := by
    have rest := restF.path
    change Steps lexerS3 restF.count {p with todo := .stmt rightF :: c.todo} t at rest
    have restored : Steps lexerS3 restF.count p t := by simpa only [restoreF] using rest
    exact (Steps.cons (step_seq lexerS3 c leftF rightF) pathF.path).trans restored
  have wholeV : Steps inlineProgram (pathV.count+1+restV.count)
      {d with todo := .stmt (.seq leftV rightV) :: d.todo} u := by
    have rest := restV.path
    change Steps inlineProgram restV.count {q with todo := .stmt rightV :: d.todo} u at rest
    have restored : Steps inlineProgram restV.count q u := by simpa only [restoreV] using rest
    exact (Steps.cons (step_seq inlineProgram d leftV rightV) pathV.path).trans restored
  exact ⟨t,u,⟨⟨_,wholeF,pathF.bytes.trans restF.bytes⟩⟩,
    ⟨⟨_,wholeV,pathV.bytes.trans restV.bytes⟩⟩,after,lastF,lastV⟩

theorem scalar (a : EntryInput) (s next : LexState) (count consumed available nextAvailable : Nat)
    (stmtF stmtV : Stmt) (envF envV outF outV : Symbolic.Env)
    (execF : Symbolic.exec LaserFragment.fn_935.locals RootSplit.Eof.scalarKeep Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Symbolic.exec S4Shape.V2.shapeRoot.locals RootSplit.Eof.scalarKeep Symbolic.noLengths envV stmtV = .ok (outV,none))
    (lookupF : ∀ nv ∈ RootSplit.Eof.inputs a next count consumed, Symbolic.read outF nv.1 = .ok nv.2)
    (lookupV : ∀ nv ∈ RootSplit.Eof.inputs a next count consumed, Symbolic.read outV nv.1 = .ok nv.2)
    (bounded : next.Bounded a) (credit : Credit a next.ntok nextAvailable) :
    Block a stmtF stmtV
      (fun c d => RootEofPair.Pair a s count consumed available c d ∧ Inputs c envF ∧ Inputs d envV)
      (fun t u => RootEofPair.Pair a next count consumed nextAvailable t u ∧
        Symbolic.Agrees t.frame t.state outF ∧ Symbolic.Agrees u.frame u.state outV) := by
  intro c d ⟨h,readsF,readsV⟩
  obtain ⟨t,u,pathF,pathV,pair,agreeF,agreeV,tailF,tailV⟩ := RootEofPair.scalar a {c with todo := .stmt stmtF :: c.todo} {d with todo := .stmt stmtV :: d.todo}
    s next count consumed available nextAvailable stmtF stmtV envF envV outF outV (h.todo _ _)
    readsF readsV execF execV lookupF lookupV bounded credit rfl rfl
  exact ⟨t,u,pathF,pathV,⟨pair,agreeF,agreeV⟩,tailF,tailV⟩

theorem pair_stable : Stable (RootEofPair.Pair a s count consumed available) := by
  intro c d tasksF tasksV h
  exact h.todo tasksF tasksV

theorem ite_true (first : Block a prepF prepV pre middle)
    (second : Block a yesF yesV middle post)
    (preStable : Stable pre) (middleStable : Stable middle)
    (testedF : ∀ c d, middle c d → evalBool c.frame c.state condF = .ok true)
    (testedV : ∀ c d, middle c d → evalBool d.frame d.state condV = .ok true) :
    Block a (.ite prepF condF yesF noF) (.ite prepV condV yesV noV) pre post := by
  intro c d h
  obtain ⟨p,q,⟨preparedF⟩,⟨preparedV⟩,mid,tailF,tailV⟩ := first
    {c with todo := .branch condF yesF noF :: c.todo} {d with todo := .branch condV yesV noV :: d.todo}
    (preStable c d _ _ h)
  have testF : step lexerS3 p = .next {p with todo := .stmt yesF :: c.todo} := by
    simp only [step,perform,tailF,testedF p q mid]
    rfl
  have testV : step inlineProgram q = .next {q with todo := .stmt yesV :: d.todo} := by
    simp only [step,perform,tailV,testedV p q mid]
    rfl
  obtain ⟨t,u,⟨branchF⟩,⟨branchV⟩,after,lastF,lastV⟩ := second
    {p with todo := c.todo} {q with todo := d.todo} (middleStable p q _ _ mid)
  have prefixF : FrozenEmit.SourcePrefix (rootWrites a)
      {c with todo := .stmt (.ite prepF condF yesF noF) :: c.todo}
      {p with todo := .stmt yesF :: c.todo} :=
    ⟨preparedF.count+2,(Steps.cons rfl preparedF.path).trans (.single testF),preparedF.bytes⟩
  have prefixV : RootPath.Prefix (rootWrites a)
      {d with todo := .stmt (.ite prepV condV yesV noV) :: d.todo}
      {q with todo := .stmt yesV :: d.todo} :=
    ⟨preparedV.count+2,(Steps.cons rfl preparedV.path).trans (.single testV),preparedV.bytes⟩
  exact ⟨t,u,⟨source_trans prefixF branchF⟩,⟨prefixV.trans branchV⟩,after,lastF,lastV⟩

theorem and_stable (left : Stable p) (right : Stable q) : Stable (fun c d => p c d ∧ q c d) := by
  intro c d tasksF tasksV h
  exact ⟨left c d tasksF tasksV h.1,right c d tasksF tasksV h.2⟩

#print axioms seq
#print axioms scalar
end SInline.RootPairedBlocks
