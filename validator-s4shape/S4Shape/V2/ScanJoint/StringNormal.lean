import S4Shape.V2.ScanJoint.StringBodyCode

-- @ref LLP 0002.003#118-s4-the-route — normal string-body certificates execute once inside the shared path and trace.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem normal_iteration (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task)
    (facts : Facts o f v pos) (advance : pos < next) (upper : next ≤ o.finish)
    (todoF : f.todo = .stmt ScanSplit.Quoted.quoteBody :: .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF)
    (todoV : v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV)
    (runF : Symbolic.execControl
      (Symbolic.controlReadAtom LaserFragment.fn_934.locals Color.keep (Scan.sourceLengths o.af)
        (Symbolic.byteFetch "b" o.af.source (o.af.n+64) f.state.mem))
      LaserFragment.fn_934.locals Color.keep (Scan.sourceLengths o.af)
      (ScanSplit.Quoted.quoteEnv pos o.finish) ScanSplit.Quoted.quoteBody = .ok (outF,.normal))
    (runV : Color.exec o.av v.state.mem (ScanSplit.Quoted.quoteEnv pos o.finish) body = .ok (outV,.normal))
    (cursorF : Symbolic.read outF "i@1393" = .ok (u64 next))
    (cursorV : Hoare.Symbolic.read outV "i@1393" = .ok (u64 next))
    (closedF : Symbolic.read outF "closed@2835" = .ok (.bool false))
    (closedV : Hoare.Symbolic.read outV "closed@2835" = .ok (.bool false)) :
    Nonempty (Iteration o f v pos tailF tailV) := by
  obtain ⟨t,u,path,lastFacts,_,_,readF,readV,agreeF,agreeV,todoT,todoU⟩ :=
    Color.read_exec_pair_env facts.color facts.frozenInputs facts.variantInputs todoF todoV runF runV cursorF cursorV
  exact ⟨⟨t,u,next,path,lastFacts,readF,readV,advance,upper,
    Or.inl ⟨agreeF _ _ closedF,agreeV _ _ closedV,todoT,todoU⟩⟩⟩

theorem plain_iteration (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task)
    (facts : Facts o f v pos) (inside : pos < o.finish) (bound : o.finish ≤ o.af.n)
    (todoF : f.todo = .stmt ScanSplit.Quoted.quoteBody :: .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF)
    (todoV : v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV)
    (notQuote : byteAt o.af f.state.mem pos ≠ 34) (notSlash : byteAt o.af f.state.mem pos ≠ 92) :
    Nonempty (Iteration o f v pos tailF tailV) := by
  have hn : o.af.n ≤ 16777214 := facts.color.frozen.source.1.1.1
  have sourceNotQuote : f.state.mem (o.af.source+BitVec.ofNat 64 pos) ≠ 34 := by
    intro eq; apply notQuote; simp [byteAt,eq]
  have sourceNotSlash : f.state.mem (o.af.source+BitVec.ofNat 64 pos) ≠ 92 := by
    intro eq; apply notSlash; simp [byteAt,eq]
  have bytes := facts.color.bytes pos (by omega)
  have runF := ScanSplit.Quoted.quote_case_Plain o.af f.state.mem pos o.finish inside bound hn sourceNotQuote sourceNotSlash
  have readsF := ScanSplit.Quoted.quote_case_Plain_reads o.af f.state.mem pos o.finish
  obtain ⟨outV,runV,cursorV,closedV⟩ := plain_certificate o.av v.state.mem pos o.finish
    (by simpa only [o.same.2.2.2.2.1] using hn) inside (by simpa only [o.same.2.2.2.2.1] using bound)
    (by simpa only [←bytes] using notQuote) (by simpa only [←bytes] using notSlash)
  exact normal_iteration o f v pos tailF tailV facts (by omega) (by omega) todoF todoV runF runV readsF.1 cursorV readsF.2 closedV

#print axioms plain_iteration
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
