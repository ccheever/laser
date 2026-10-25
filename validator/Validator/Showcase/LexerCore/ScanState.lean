import Validator.Showcase.LexerCore.ScanResources
import Validator.Showcase.LexerCore.StateFacts

/-!
[inferred] Classification fields need an additional proof-side invariant:
`ScanInvariant`'s resource facts alone do not express first-token recovery.
No public contract or C1/C2 helper obligation is changed here.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — first-token refusal recovery and byte credits.
-/
namespace Validator.Showcase.FragmentV1.Lexer
variable {a : EntryInput} {c : Config} {s initial current : LexState}
  {start finish available kind depth : Nat}

/-- Depth changes only when a token has successfully completed. -/
def ScanFlags (initial current : LexState) : Prop :=
  (current.seen = 0 → current.depth = initial.depth ∧ current.first = 0 ∧ current.second = 0) ∧
  (current.seen = 1 → current.second = 0)

 theorem scan_flags_initial (ready : ScanReady a c s start finish available) : ScanFlags s s := by
  rcases ready with ⟨_,_,_,_,_,_,_,_,_,_,seen,first,second,_⟩
  exact ⟨fun _ => ⟨rfl,first,second⟩,fun _ => second⟩

/-- At a loop header, no completed token also means no cursor movement.
The initial nonspace/noncomment facts can therefore rule out a zero-token
successful exit. During a failed token's internal loops this fact is not used. -/
def ScanHeaderFlags (initial current : LexState) (start cursor : Nat) : Prop :=
  ScanFlags initial current ∧ (current.seen = 0 → cursor = start)

 theorem scan_header_flags_initial (ready : ScanReady a c s start finish available) :
    ScanHeaderFlags s s start start := ⟨scan_flags_initial ready,fun _ => rfl⟩

 theorem scan_header_flags_whitespace (a : EntryInput) (c : Config)
    (initial current : LexState) (start cursor : Nat)
    (flags : ScanHeaderFlags initial current start cursor)
    (nonspace : spaceByte (byteAt a c.state.mem start) = false)
    (space : spaceByte (byteAt a c.state.mem cursor) = true) :
    ScanHeaderFlags initial current start (cursor+1) := by
  refine ⟨flags.1,?_⟩
  intro zero
  have same := flags.2 zero
  rw [same,nonspace] at space
  contradiction

 theorem scan_success_has_token (a : EntryInput) (c : Config)
    (initial current : LexState) (start finish cursor : Nat)
    (flags : ScanHeaderFlags initial current start cursor) (nonempty : start < finish)
    (noncomment : ¬ (byteAt a c.state.mem start = 47 ∧ byteAt a c.state.mem (start+1) = 47))
    (exit : cursor = finish ∨
      (byteAt a c.state.mem cursor = 47 ∧ byteAt a c.state.mem (cursor+1) = 47)) :
    1 ≤ current.seen := by
  by_cases zero : current.seen = 0
  · have same := flags.2 zero
    rcases exit with finished | comment
    · omega
    · exact False.elim (noncomment (by simpa only [same] using comment))
  · omega

/-- The frozen classification assignments occur before emit; emit then changes
only ntok, with suppression determined by the unchanged refusal count. -/
def completedToken (s : LexState) (kind depth : Nat) : LexState :=
  { s with
    ntok := s.ntok + (if s.nref = 0 then 1 else 0)
    depth := depth
    seen := s.seen+1
    first := if s.seen = 0 then kind else s.first
    second := if s.seen = 1 then kind else s.second }

 theorem completed_token_flags (flags : ScanFlags initial current) :
    ScanFlags initial (completedToken current kind depth) := by
  constructor
  · intro impossible
    change current.seen+1 = 0 at impossible
    omega
  · intro one
    change current.seen+1 = 1 at one
    have zero : current.seen = 0 := by omega
    have second := (flags.1 zero).2.2
    simp [completedToken,zero,second]

 theorem completed_token_bounded (a : EntryInput) (initial current : LexState)
    (start finish cursor next kind depth : Nat)
    (bounded : current.Bounded a) (nref : current.nref = initial.nref)
    (initialDepth : initial.depth ≤ start) (ordered : start ≤ cursor)
    (advance : cursor < next) (nextBound : next ≤ finish) (finishBound : finish ≤ a.n)
    (seen : current.seen ≤ cursor-start)
    (depthCharge : current.depth ≤ initial.depth+(cursor-start))
    (newDepth : depth ≤ current.depth+1) (kindBound : kind ≤ 41)
    (credit : Credit a current.ntok remaining) (room : finish-cursor ≤ remaining) :
    (completedToken current kind depth).Bounded a ∧
      (completedToken current kind depth).seen ≤ next-start ∧
      depth ≤ initial.depth+(next-start) := by
  rcases bounded with ⟨ntokBound,nrefBound,oldDepth,lineBound,baseBound,seenBound,firstBound,secondBound⟩
  rcases credit with ⟨paid,capacity⟩
  have count : current.ntok + (if current.nref = 0 then 1 else 0) ≤ a.tokenCapacity := by
    split <;> omega
  refine ⟨⟨count,nrefBound,by dsimp [completedToken]; omega,lineBound,baseBound,
    by dsimp [completedToken]; omega,?_,?_⟩,by dsimp [completedToken]; omega,by omega⟩
  · dsimp [completedToken]; split <;> omega
  · dsimp [completedToken]; split <;> omega

 theorem completed_token_credit (a : EntryInput) (initial current : LexState)
    (start finish cursor next available kind depth : Nat)
    (nref : current.nref = initial.nref) (ordered : start ≤ cursor)
    (advance : cursor < next) (nextBound : next ≤ finish)
    (seen : current.seen ≤ cursor-start)
    (count : current.ntok = initial.ntok + (if initial.nref = 0 then current.seen else 0))
    (credit : Credit a current.ntok (available-(current.ntok-initial.ntok)))
    (room : finish-cursor ≤ available-(current.ntok-initial.ntok)) :
    let after := completedToken current kind depth
    after.ntok = initial.ntok + (if initial.nref = 0 then after.seen else 0) ∧
      Credit a after.ntok (available-(after.ntok-initial.ntok)) ∧
      finish-next ≤ available-(after.ntok-initial.ntok) := by
  dsimp [completedToken]
  rcases credit with ⟨paid,capacity⟩
  by_cases suppress : initial.nref = 0
  · have currentZero : current.nref = 0 := nref.trans suppress
    simp only [suppress,currentZero,↓reduceIte] at count ⊢
    exact ⟨by omega,⟨by omega,capacity⟩,by omega⟩
  · have currentNonzero : current.nref ≠ 0 := by omega
    simp only [suppress,currentNonzero,↓reduceIte,Nat.add_zero] at count ⊢
    exact ⟨count,⟨paid,capacity⟩,by omega⟩

/-- Common join after a completed token and emit. Path-specific proofs supply
progress, the one-step depth bound, and the helper's actual initialized prefix. -/
theorem scan_invariant_after_token (a : EntryInput) (before after : Config)
    (initial current : LexState) (start finish cursor next available kind depth badCol : Nat)
    (inv : ScanInvariant a before initial current start finish cursor available)
    (flags : ScanFlags initial current) (initialDepth : initial.depth ≤ start)
    (advance : cursor < next) (nextBound : next ≤ finish)
    (newDepth : depth ≤ current.depth+1) (kindBound : kind ≤ 41)
    (source : Source a after) (tokens : Tokens a after) (pool : Pool a after)
    (inputs : Inputs after ((completedToken current kind depth).values "s@1319" ++
      [("i@1393",u64 next)]))
    (bad : Inputs after [("bad_col@1360",u32 badCol)])
    (badLower : 1 ≤ badCol) (badUpper : badCol ≤ finish-initial.base+1)
    (tokPrefix : TokenPrefix a after (completedToken current kind depth).ntok) :
    ScanInvariant a after initial (completedToken current kind depth) start finish next available ∧
      ScanFlags initial (completedToken current kind depth) := by
  rcases inv with ⟨oldSource,oldTokens,oldPool,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depthCharge,ntok,oldInputs,oldBad,oldPrefix,credit,room,tail⟩
  obtain ⟨afterBounded,afterSeen,afterDepth⟩ := completed_token_bounded a initial current
    start finish cursor next kind depth bounded nref initialDepth ordered advance nextBound finishBound
    seen depthCharge newDepth kindBound credit room
  obtain ⟨afterCount,afterCredit,afterRoom⟩ := completed_token_credit a initial current
    start finish cursor next available kind depth nref ordered advance nextBound seen ntok credit room
  refine ⟨⟨source,tokens,pool,afterBounded,by omega,nextBound,finishBound,
    nref,line,base,afterSeen,afterDepth,afterCount,inputs,
    ⟨badCol,bad,badLower,badUpper⟩,tokPrefix,afterCredit,afterRoom,?_⟩,
    completed_token_flags flags⟩
  exact template_tail_of_credit a _ _ _ afterCredit afterRoom source.1.1.2.2.1

/-- Every exit uses the actual cursor and diagnostic cell, rather than an
invented high-level scan result. The caller supplies its checked exit value. -/
theorem scan_returned_of_invariant (a : EntryInput) (before c : Config) (initial current : LexState)
    (start finish cursor available code : Nat)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (legal : code = 0 ∨ (3 ≤ code ∧ code ≤ 7))
    (success : code = 0 → 1 ≤ current.seen)
    (effect : Effect LaserFragment.fn_934 before c (scanWrites a initial start finish) scanMutable) :
    ScanReturned a before initial start finish available [u32 code] c := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  refine ⟨current,cursor,badCol,code,rfl,legal,?_,bounded,nref,line,base,
    ordered,cursorBound,seen,depth,ntok,flags.1,flags.2,success,badLower,badUpper,
    tokPrefix,credit,src,tokens,pool,effect⟩
  simpa only [List.append_assoc,List.singleton_append] using inputs.join badRead

#print axioms scan_success_has_token
#print axioms completed_token_flags
#print axioms completed_token_bounded
#print axioms completed_token_credit
#print axioms scan_returned_of_invariant
#print axioms scan_invariant_after_token
end Validator.Showcase.FragmentV1.Lexer
