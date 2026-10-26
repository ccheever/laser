import S4Shape.V2.ScanJoint.StringEscapeCode

-- @ref LLP 0002.003#118-s4-the-route — accepted escape iterations reuse the frozen certificates and the common normal replay lift.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem frozen_escape_certificate (a : EntryInput) (m : Mem) (pos finish escape : Nat)
    (hn : a.n ≤ 16777214) (more : pos+1 < finish) (bound : finish ≤ a.n)
    (slash : byteAt a m pos = 92) (escaped : byteAt a m (pos+1) = escape) (allowed : AllowedEscape escape) :
    ∃ out, Symbolic.execControl
      (Symbolic.controlReadAtom LaserFragment.fn_934.locals Color.keep (Scan.sourceLengths a)
        (Symbolic.byteFetch "b" a.source (a.n+64) m))
      LaserFragment.fn_934.locals Color.keep (Scan.sourceLengths a)
      (ScanSplit.Quoted.quoteEnv pos finish) ScanSplit.Quoted.quoteBody = .ok (out,.normal) ∧
      Symbolic.read out "i@1393" = .ok (u64 (pos+1+1)) ∧
      Symbolic.read out "closed@2835" = .ok (.bool false) := by
  have slashBits : m (a.source+BitVec.ofNat 64 pos) = 92 := by
    apply BitVec.eq_of_toNat_eq; exact slash
  rcases allowed with rfl | rfl | rfl | rfl | rfl | rfl
  · have escapeBits : m (a.source+BitVec.ofNat 64 (pos+1)) = 110 := by
      apply BitVec.eq_of_toNat_eq; exact escaped
    exact ⟨_,ScanSplit.Quoted.quote_case_Escape110 a m pos finish (by omega) bound hn slashBits more escapeBits,
      ScanSplit.Quoted.quote_case_Escape110_reads a m pos finish⟩
  · have escapeBits : m (a.source+BitVec.ofNat 64 (pos+1)) = 116 := by
      apply BitVec.eq_of_toNat_eq; exact escaped
    exact ⟨_,ScanSplit.Quoted.quote_case_Escape116 a m pos finish (by omega) bound hn slashBits more escapeBits,
      ScanSplit.Quoted.quote_case_Escape116_reads a m pos finish⟩
  · have escapeBits : m (a.source+BitVec.ofNat 64 (pos+1)) = 34 := by
      apply BitVec.eq_of_toNat_eq; exact escaped
    exact ⟨_,ScanSplit.Quoted.quote_case_Escape34 a m pos finish (by omega) bound hn slashBits more escapeBits,
      ScanSplit.Quoted.quote_case_Escape34_reads a m pos finish⟩
  · have escapeBits : m (a.source+BitVec.ofNat 64 (pos+1)) = 92 := by
      apply BitVec.eq_of_toNat_eq; exact escaped
    exact ⟨_,ScanSplit.Quoted.quote_case_Escape92 a m pos finish (by omega) bound hn slashBits more escapeBits,
      ScanSplit.Quoted.quote_case_Escape92_reads a m pos finish⟩
  · have escapeBits : m (a.source+BitVec.ofNat 64 (pos+1)) = 96 := by
      apply BitVec.eq_of_toNat_eq; exact escaped
    exact ⟨_,ScanSplit.Quoted.quote_case_Escape96 a m pos finish (by omega) bound hn slashBits more escapeBits,
      ScanSplit.Quoted.quote_case_Escape96_reads a m pos finish⟩
  · have escapeBits : m (a.source+BitVec.ofNat 64 (pos+1)) = 36 := by
      apply BitVec.eq_of_toNat_eq; exact escaped
    exact ⟨_,ScanSplit.Quoted.quote_case_Escape36 a m pos finish (by omega) bound hn slashBits more escapeBits,
      ScanSplit.Quoted.quote_case_Escape36_reads a m pos finish⟩

theorem escape_iteration (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task)
    (facts : Facts o f v pos) (more : pos+1 < o.finish) (bound : o.finish ≤ o.af.n)
    (todoF : f.todo = .stmt ScanSplit.Quoted.quoteBody :: .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF)
    (todoV : v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV)
    (slash : byteAt o.af f.state.mem pos = 92)
    (allowed : AllowedEscape (byteAt o.af f.state.mem (pos+1))) :
    Nonempty (Iteration o f v pos tailF tailV) := by
  have hn : o.af.n ≤ 16777214 := facts.color.frozen.source.1.1.1
  have bytes := facts.color.bytes pos (by omega)
  have bytes1 := facts.color.bytes (pos+1) (by omega)
  obtain ⟨outF,runF,cursorF,closedF⟩ := frozen_escape_certificate o.af f.state.mem pos o.finish
    (byteAt o.af f.state.mem (pos+1)) hn more bound slash rfl allowed
  obtain ⟨outV,runV,cursorV,closedV⟩ := escape_certificate o.av v.state.mem pos o.finish
    (byteAt o.af f.state.mem (pos+1)) (by simpa only [o.same.2.2.2.2.1] using hn) more
    (by simpa only [o.same.2.2.2.2.1] using bound) (by simpa only [←bytes] using slash) bytes1.symm allowed
  exact normal_iteration o f v pos tailF tailV facts (by omega) (by omega) todoF todoV runF runV cursorF cursorV closedF closedV

#print axioms escape_iteration
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
