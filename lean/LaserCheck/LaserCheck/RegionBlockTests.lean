import LaserCheck.RegionBlocks

namespace Laser.RegionCredits

-- @ref LLP 0046.044.002#revision — an entry count already owns its
-- register at instruction zero. A masked initializer owns its full prefix.
example : !(checkWord [] [] [⟨3,3,3,1,none,0,3,.down⟩] 0 0xd2800003
    ⟨16,16,0,0,0,[(1,[])]⟩) := by decide +kernel
example : !Clock.disjoint ⟨1,3,2,1,some 0,0,5,.down⟩ ⟨2,3,2,1,some 4,3,10,.masked 5 6⟩ := by decide +kernel
example : Clock.disjoint ⟨1,3,2,1,some 0,0,5,.down⟩ ⟨2,3,2,1,some 5,3,10,.masked 6 7⟩ := by decide +kernel
example : !clockOK [0x53007c62,0xd65f03c0] ⟨2,4,2,1,some 0,0,2,.down⟩ := by decide +kernel

private def splitCounts : List Clock :=
  [⟨0,3,2,2,some 9,0,18,.down⟩,⟨2,3,2,2,some 3,0,9,.down⟩,⟨5,3,5,1,some 12,3,18,.masked 13 14⟩]
private def pretest (w : Nat) (gain : List Nat) :=
  targets [] splitCounts 0 w ⟨16,16,0,0,0,[(2,[]),(1,gain)]⟩
example : pretest 0x34000043 [0,2] && !pretest 0x34000043 [0,2,5] &&
    pretest 0xb4000043 [] && !pretest 0xb4000043 [0,2] := by decide +kernel
example : !(checkWord [] [] splitCounts 6 0x17fffffd
    ⟨16,16,0,0,0,[(3,[])]⟩) := by decide +kernel
example : !(checkWord [] [(0,false)] [] 0 0xd2800000
    ⟨16,16,0,0,0,[(1,[])]⟩) := by decide +kernel

end Laser.RegionCredits

namespace Laser.RegionCredits

-- @ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field
-- The W register containing the second field of an eight-byte
-- record has no proof, even though the entire pair fits.
private def pairLoad (word : Nat) : Arc :=
  ⟨1,word,⟨16,0,0,8,8,[(2,[])]⟩,2⟩
private def exampleLoan : Loan := ⟨4,0,5,1,8,1,2⟩
private def exampleIndex : Index := ⟨[⟨2,1,8,2⟩],[],[exampleLoan],[],[],[]⟩
private def reuse (word r : Nat) :=
  (support exampleIndex (pairLoad word) (.below r 1)).contains [.complete exampleLoan]
example : reuse 0x28c10c02 2 && !reuse 0x28c10c02 3 &&
    !reuse 0xa8c10c02 2 && !reuse 0x39400002 2 := by decide +kernel
example : fieldOffset (pairLoad 0x297f0c02) 3 == some (-4) := by decide +kernel
example : !(support exampleIndex (pairLoad 0x28c10c02) (.zeroBit 2 2)).contains
    [.complete exampleLoan] := by decide +kernel

-- @ref LLP 0048.003#revision — independent negative controls.
-- The same numbered D, Q and structure registers grant no X facts.
private def bankTest (w high move : Nat) : Bool :=
  let s : Step := ⟨16,0,0,high,move,[]⟩
  transfer [(0,false)] [] 0 w s && !loadDest s w 0 && !writesW s w 0 &&
    !(transfer [(0,false)] [] 0 w {s with high := high-1 : Step})
example : bankTest 0xfd400000 8 0 && bankTest 0x3dc00000 16 0 &&
    bankTest 0x4cdf8000 32 32 && bankTest 0x0c408000 16 0 := by decide +kernel
example : [0x4cdf8007,0x4cdf801f,0x4cc08000,0x0c408c00,0x4c9f8000].all fun w =>
    !transfer [(0,false)] [] 0 w ⟨16,0,0,32,32,[]⟩ := by decide +kernel

-- Preserve position, data width and both pair destinations.
private def expectsQ (w : Nat) :=
  vectorImage [w] == [(0,VectorOp.pairQ 0 1 0 true 1 32)]
example : expectsQ 0xacc10400 && !expectsQ 0xacc10001 && !expectsQ 0xacc08400 &&
    !expectsQ 0x28c10400 := by decide +kernel

-- Valid alternative words must give a different typed claim.
private def differs (a b : Nat) :=
  (decodeVector a).isSome && (decodeVector b).isSome && vectorImage [a] != vectorImage [b]
example : differs 0x0e220020 0x2e220020 && differs 0x2e221020 0x6e221020 &&
    differs 0x0f0e8c20 0x0f0e8420 && differs 0x4f0e8c20 0x4f0d8c20 &&
    differs 0x4cdf8000 0x4cdf8400 && differs 0x4cdf8000 0x4c408000 &&
    differs 0x4e081c00 0x4e181c00 && differs 0x4e201c00 0x6e201c00 &&
    differs 0x3dc00000 0xfd400000 := by decide +kernel

-- A branch can skip the splat to v2. It cannot then use v2 for
-- accumulation or a high-half insert without an entry value.
private def joined (op : Nat) (live : List Nat) (inputs : Nat) :=
  let node := fun edges => (⟨⟨16,16,0,0,0,edges⟩,[]⟩ : Site)
  vectorFlow [0x34000040,0x4f00e402,op] [node [(2,[]),(1,[])],node [(2,[])],node []]
    live inputs 0
example : joined 0x6e202802 [1,1,1] 1 && joined 0x0f0e8c02 [1,1,1] 1 &&
    !(joined 0x6e206802 [1,1,1] 1) && !(joined 0x4f0e8c02 [1,1,1] 1) &&
    !(joined 0x6e206802 [1,1,5] 1) && joined 0x6e206802 [5,1,5] 5 := by decide +kernel

-- INS with the same low register bits as a protected scalar is legal.
-- A preserved vector register or a different lane width is outside the ABI.
example : plain 0x4e181c11 && !plain 0x4e181c08 && !plain 0x4e141c10 := by decide +kernel
example : checkExit [0x37080041,0xd65f03c0,0xd65f03c0] ⟨.bitSet,0,1,1⟩ &&
    !checkExit [0x37080041,0xd65f03c0,0xd65f03c0] ⟨.bitSet,0,1,2⟩ := by decide +kernel

-- LLVM MC fixtures. LDP w2,w3 / x2,x3 / q2,q3 from x0, using a
-- two-element displacement. Test displacement and width separately.
private def pairTrials (size : Int) (post pre ahead behind : Nat) : Bool :=
  let ok := fun w lo hi mov => transfer [(0,false)] [] 0 w ⟨16,0,lo,hi,mov,[]⟩
  ok post 0 size size && !(ok post 0 (size/2) (size/2)) &&
  ok pre size 0 (-size) && !(ok pre (size/2) 0 (-size/2)) &&
  ok ahead 0 (2*size) 0 && !(ok ahead 0 (2*size-1) 0) &&
  ok behind size 0 0 && !(ok behind (size-1) 0 0)

example : pairTrials 8 0x28c10c02 0x29ff0c02 0x29410c02 0x297f0c02 := by decide +kernel
example : pairTrials 16 0xa8c10c02 0xa9ff0c02 0xa9410c02 0xa97f0c02 := by decide +kernel
example : pairTrials 32 0xacc10c02 0xadff0c02 0xad410c02 0xad7f0c02 := by decide +kernel

-- Clobber a bridge register, a protected W/X alias or a second lane.
example : [0xa8c10c10,0x28c10c01,0xa8c14002,0xacc10c08,0x28c10802].all
    (fun w => !transfer [(0,false)] [⟨1,1,1,1,some 0,0,4,.down⟩] 1 w
      ⟨16,0,0,if w == 0xacc10c08 then 32 else if w / 2^31 == 0 then 8 else 16,
        if w == 0xacc10c08 then 32 else if w / 2^31 == 0 then 8 else 16,[]⟩) := by decide +kernel

-- No re-entry into an active phase from a retired clock. No jumping
-- over normalization. No entering the middle of a flags dependency.
example : !(checkWord [] [] [⟨1,1,1,1,some 0,0,3,.down⟩] 3 0x17ffffff
    ⟨16,16,0,0,0,[(2,[])]⟩) := by decide +kernel
example : !(checkWord [] [] [⟨1,1,1,1,some 1,0,3,.down⟩] 0 0x14000002
    ⟨16,16,0,0,0,[(2,[])]⟩) := by decide +kernel
example : !(checkWord [0x14000002,0xf1000421,0x54ffffe1] [] [] 0 0x14000002
    ⟨16,16,0,0,0,[(2,[])]⟩) := by decide +kernel

-- Release must never hide a later access, even when its bias is zero.
example : !(Ready [⟨⟨16,16,0,0,0,[(1,[])]⟩,[]⟩,⟨⟨16,0,0,8,8,[]⟩,[]⟩]
    ⟨1,[],[8,8],[0]⟩) := by decide +kernel

end Laser.RegionCredits

namespace Laser.RegionCredits

-- CMP w2,w1 followed by B.HS, or B.NE with only the condition changed.
private def earlyWords : Words := [0x6b01005f,0x54000042,0xd65f03c0,0xd65f03c0]
example : checkExit earlyWords ⟨.atLeast,1,2,1⟩ := by decide +kernel
example : !(checkExit earlyWords ⟨.unequal,1,2,1⟩) := by decide +kernel
example : !(checkExit (earlyWords.set 1 0x54000041) ⟨.atLeast,1,2,1⟩) := by decide +kernel
example : checkExit (earlyWords.set 1 0x54000041) ⟨.unequal,1,2,1⟩ := by decide +kernel

-- Changing the compared low word before an otherwise valid prefix
-- must not make the test driver's original value authoritative.
example : !(checkExit (0xd2800002 :: earlyWords) ⟨.atLeast,2,2,1⟩) := by decide +kernel
example : !(checkExit (0xd1000421 :: earlyWords) ⟨.atLeast,2,2,1⟩) := by decide +kernel
example : !(checkExit (0x91000421 :: earlyWords) ⟨.atLeast,2,2,1⟩) := by decide +kernel

-- Register 31 means SP for ADD and XZR for CBZ.
example : !checkExit [0x9100043f,0xb400005f,0xd65f03c0,0xd65f03c0]
    ⟨.maximum,1,1,16⟩ := by decide +kernel

-- A full-width entry counter always spends one. No user-supplied
-- stride or predicate can authorize a truncated entry value.
example : !(clockOK [0xd65f03c0] ⟨3,3,3,2,none,0,1,.down⟩) := by decide +kernel
example : !(clockOK [0x53007c21,0xd65f03c0] ⟨1,1,1,3,some 0,0,2,.down⟩) := by decide +kernel

-- Sign-extending loads are outside the subset. Bypass edges cannot
-- reuse a carry comparison on the strength of another predecessor.
example : !(checkWord [] [(0,false)] [] 0 0xb9800001
    ⟨16,0,0,4,0,[(1,[])]⟩) := by decide +kernel
example : !(checkWord [] [(0,false)] [] 0 0x39800001
    ⟨16,0,0,1,0,[(1,[])]⟩) := by decide +kernel
example : !(checkWord [] [(0,false)] [] 0 0x69400801
    ⟨16,0,0,8,0,[(1,[])]⟩) := by decide +kernel
example : !(indexedEdges [0x34000042,0x6b01005f,0x54000042,0xd65f03c0,0xd65f03c0]
    [⟨⟨16,16,0,0,0,[(2,[]),(1,[])]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[(2,[])]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[(4,[]),(3,[])]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[]⟩,[]⟩,⟨⟨16,16,0,0,0,[]⟩,[]⟩]
    ⟨[],[[],[],[.compared 2 1],[.below 2 1],[]],[],[],[],[]⟩) := by decide +kernel

-- Cycle checks X2 and X6 against W1. The second B.HS fallthrough
-- keeps either established bound. Overwriting an index kills just
-- that comparison, while overwriting the shared cap kills both.
private def stillBelow (w r : Nat) :=
  (support ⟨[],[],[],[],[],[]⟩ ⟨1,w,⟨16,16,0,0,0,[]⟩,2⟩ (.below r 1)).contains [.below r 1]
example : stillBelow 0x54000042 2 && stillBelow 0x54000042 6 := by decide +kernel
example : !stillBelow 0xd2800002 2 && stillBelow 0xd2800002 6 := by decide +kernel
example : stillBelow 0xd2800006 2 && !stillBelow 0xd2800006 6 := by decide +kernel
example : !stillBelow 0xd2800001 2 && !stillBelow 0xd2800001 6 := by decide +kernel

-- STR X3,[X5,#8] ends exactly at byte 16. A read-only view or
-- a block just one byte smaller must fail independently of the parser.
private def storeBlock (size : Nat) (edit : Bool) :=
  transfer [(0,edit)] [] 4 0xf90004a3 ⟨16,5,0,16,0,[(5,[])]⟩
    [.block 5 ⟨0,1,size,0⟩]
example : storeBlock 16 true && !storeBlock 16 false && !storeBlock 15 true := by decide +kernel

-- Reuse the counter as data after retirement, but never resurrect it.
example : !(checkWord [] [] [⟨3,3,3,1,none,0,3,.down⟩] 3 0x17ffffff
    ⟨16,16,0,0,0,[(2,[])]⟩) := by decide +kernel

end Laser.RegionCredits

-- @ref LLP 0048.004#revision — independently check use boundaries and roles.
namespace Laser.RegionCredits

private def sequence (to : Nat) : List Site :=
  [⟨⟨16,16,0,0,0,[(to,[])]⟩,[]⟩, ⟨⟨16,16,0,0,0,[(2,[])]⟩,[]⟩,
   ⟨⟨16,16,0,0,0,[(3,[])]⟩,[]⟩, ⟨⟨16,16,0,0,0,[]⟩,[]⟩]
private def shapePair : Words := [0x6e600802, 0x4e622402]
private def checkPair (start source result to : Nat) (words : Words) :=
  programOK ([0x14000001] ++ words ++ [0xd65f03c0]) (sequence to) ⟨start,words,source,result⟩
example : checkPair 1 1 4 1 shapePair && !checkPair 0 1 4 1 shapePair &&
    !checkPair 1 5 4 1 shapePair && !checkPair 1 1 0 1 shapePair &&
    !checkPair 1 1 4 2 shapePair && !checkPair 1 1 4 1 [0x3dc00002,0x4e622402] &&
    !checkPair 1 1 4 1 [0x6e600802,0x4e632402] &&
    !checkPair 1 1 4 1 [0x6e600802,0x4e622403] := by decide +kernel

-- @ref LLP 0049.015.000#revision — the final member of this table
-- is v0. Changing just the miss policy introduces a new dependency.
example : decodeVector 0x0e0423e4 == some (.table 4 31 4 2 false false) &&
    decodeVector 0x4e0173a0 == some (.table 0 29 1 4 true true) &&
    differs 0x4e000000 0x4e001000 && differs 0x4e000000 0x0e000000 &&
    differs 0x4e010000 0x4e002000 && differs 0x4e010000 0x4e000020 &&
    vectorReads 0x4e0173a0 0 == 0xe0000003 &&
    vectorWrites 0x4e0173a0 == 1 &&
    vectorReads 0x4e010040 0 == 6 && vectorReads 0x4e011040 0 == 7 &&
    checkPair 1 6 1 1 [0x4e010040,0x4e011040] &&
    !checkPair 1 6 1 1 [0x4e011040,0x4e010040] &&
    !checkPair 1 6 1 1 [0x4e012040,0x4e011040] &&
    -- v7 followed by forbidden v8, invalid index, destination and size.
    (decodeVector 0x4e0020e0).isNone && (decodeVector 0x4e080000).isNone &&
    (decodeVector 0x4e000008).isNone && (decodeVector 0x4e400000).isNone &&
    (decodeVector 0x14e000000).isNone := by decide +kernel

-- Freeze the requested words, then vary only the image, the evidence
-- ranges or an incoming branch. SHADD and SHSUB have identical masks.
private def pairProof : RegisterProgram := ⟨1,shapePair,1,4⟩
private def imageFor (op : Nat) := [0x14000001,0x6e600802,op,0xd65f03c0]
private def pairImage := imageFor 0x4e622402
example : programsOK pairImage (sequence 1) [(1,2)] [pairProof] &&
    !programsOK (imageFor 0x4e620402) (sequence 1) [(1,2)] [pairProof] &&
    !programsOK pairImage (sequence 1) [(1,2)] [] &&
    !programsOK pairImage (sequence 1) [(1,2)] [pairProof,pairProof] &&
    !programsOK pairImage (sequence 1) [(1,2),(1,2)] [pairProof,pairProof] &&
    !programsOK pairImage (sequence 1) [(1,2),(2,1)]
      [pairProof,⟨2,[0x4e622402],5,4⟩] &&
    !programsOK (pairImage.set 0 0x14000002) (sequence 2) [(1,2)] [pairProof]
    := by decide +kernel

-- Map equality alone cannot distinguish all requested instructions.
private def collision (base : Nat) :=
  decodeVector (base+0x10020) == some (.route 0 1 (some 1) 64 true base [0,2])
example : collision 0x4ec01800 && collision 0x4ec02800 && collision 0x4ec03800 &&
    differs 0x4ec11820 0x4ec12820 && differs 0x4ec12820 0x4ec13820 &&
    differs 0x4e622402 0x4e602442 && differs 0x4e622402 0x6e622402 &&
    differs 0x4e620402 0x4e621402 && differs 0x2e013800 0x2e013000 &&
    [0x2e014000,0x0ec13800,0x6ea00800,0x0e213900,0x4ee10400,0x4e213400].all
      (fun w => (decodeVector w).isNone) := by decide +kernel

end Laser.RegionCredits

-- @ref LLP 0048.006#revision — equal masks and equal spans can
-- describe different data or different encodings of the same data.
namespace Laser.RegionCredits

private def tupleStore (w size move : Nat) (edit : Bool) :=
  transfer [(0,edit)] [] 0 w ⟨16,0,0,size,move,[(1,[])]⟩

example : vectorAccess 0x4cdf0800 == some (.tuple 0 0 16 4 4 4 true true) &&
    vectorAccess 0x4cdf2800 == some (.tuple 0 0 16 4 4 1 true true) &&
    vectorAccess 0x0cdf6c1d == some (.tuple 29 0 8 8 3 1 true true) &&
    vectorAccess 0x0cdf4c1d == none && vectorAccess 0x4cdf0805 == none &&
    vectorAccess 0x4cdf081d == none && vectorAccess 0x4cdf1800 == none &&
    vectorAccess 0x4cc10800 == none && vectorAccess 0x4c410800 == none &&
    vectorAccess 0x4cdf0a00 == none := by decide +kernel

example : vectorWrites 0x4cdf0800 == 15 && vectorReads 0x4c9f0800 0 == 15 &&
    vectorReads 0x4c9f401d 0 == 0xe0000000 &&
    !vectorFits 7 (vectorReads 0x4c9f0800 0) &&
    !vectorFits 13 (vectorReads 0x4c9f0800 0) &&
    vectorImage [0x4c9f2000] != vectorImage [0x4c9f2c00] &&
    vectorImage [0x4c9f0000] != vectorImage [0x4c9f2000] := by decide +kernel

example : tupleStore 0x4c9f0800 64 64 true &&
    !tupleStore 0x4c9f0800 64 64 false && !tupleStore 0x4c9f0800 63 64 true &&
    !tupleStore 0x4c9f0800 64 48 true && !tupleStore 0x4c9f0800 64 0 true &&
    tupleStore 0x4c002000 64 0 true && tupleStore 0x0cdf4000 24 24 false &&
    !tupleStore 0x0cdf4000 16 16 false := by decide +kernel

end Laser.RegionCredits

-- @ref LLP 0048.007#decision — exercise the independent checker
-- directly, including false evidence the proposer would never emit.
namespace Laser.RegionCredits

private def gap (cc : Nat) (edges : List Edge)
    (mid := 0xd2800029) (late : List Edge := []) (stop := 4)
    (base := 1) (sub := 0xf1000442) (otherDebit := 16) :=
  let w := 0x54ffffa0 + cc
  let ws := [sub,mid,0x4c9f0000 + 32*base,w,0xd65f03c0]
  let step : Step := ⟨16,16,0,0,0,edges⟩
  let code : List Site :=
    [⟨⟨2,16,0,0,0,[(1,[])]⟩,[]⟩,⟨⟨otherDebit,16,0,0,0,[(2,[])]⟩,[]⟩,
     ⟨⟨16,base,0,64,64,[(3,[])]⟩,[]⟩,⟨step,[]⟩,⟨⟨16,16,0,0,0,late⟩,[]⟩]
  targets ws [⟨2,2,2,1,none,0,stop,.down⟩] 3 w step code

private def takenCredit : List Edge := [(0,[2]),(4,[])]
private def afterCredit : List Edge := [(0,[]),(4,[2])]

example : gap 1 takenCredit && gap 0 afterCredit &&
    !gap 1 afterCredit && !gap 0 takenCredit && !gap 1 [(0,[1]),(4,[])] &&
    !gap 1 takenCredit (stop := 3) && !gap 1 takenCredit (otherDebit := 5) &&
    !gap 1 takenCredit (sub := 0xd1000442) := by decide +kernel

example : !gap 1 takenCredit 0x6b03007f && !gap 1 takenCredit 0x53007c42 &&
    !gap 1 takenCredit 0xd2800022 && !gap 1 takenCredit (base := 2) &&
    !gap 1 takenCredit 0 && [1,2,3].all (fun i => !gap 1 takenCredit (late := [(i,[])]))
    := by decide +kernel

end Laser.RegionCredits

namespace Laser.RegionCredits

-- A complete countdown certificate, both branch directions. The
-- checker can reject a new entry even when its word and edge agree.
private def countdown (eq : Bool) (mid := 0x4f00e400) (gain := [2])
    (stop := 6) (skip := 5) :=
  let ws : Words := [0xb4000002 + skip*32,0xf1000442,mid,
    if eq then 0x54000040 else 0x54ffffc1,
    if eq then 0x17fffffd else 0xd65f03c0,0xd65f03c0]
  let site := fun (es : List Edge) (positive : List Nat) (dec : Nat) =>
    Site.mk ⟨dec,16,0,0,0,es⟩ positive
  let code := [site [(skip,[]),(1,[2])] [] 16, site [(2,[])] [2] 2,
    site [(3,[])] [] 16,
    site (if eq then [(5,[]),(4,gain)] else [(1,gain),(4,[])]) [] 16,
    if eq then site [(1,[])] [2] 16 else site [] [] 16,site [] [] 16]
  validImage ws [] [⟨2,2,2,1,none,0,stop,.down⟩] [] ⟨[],[],[],[],[],[]⟩
    code [⟨32,[(2,4)],[2,0,3,2,1,1],[]⟩]

example : countdown true && countdown false && countdown false 0x4e201c00 &&
    !countdown true (gain := [1]) && !countdown false (skip := 2) &&
    !countdown true (skip := 3) && !countdown false (stop := 3) &&
    !countdown false 0x6b03007f && !countdown false 0x53007c42 &&
    !countdown false 0xd2800022 := by decide +kernel

example : gap 1 takenCredit 0xf9000029 && gap 1 takenCredit 0xb8004429 &&
    gap 1 takenCredit 0xa9002829 && !gap 1 takenCredit 0xb8000029 &&
    !gap 1 takenCredit 0x38200429 && !gap 1 takenCredit 0x28002829 := by decide +kernel

example : writes ⟨16,0,0,16,0,[]⟩ 0xa9400801 2 := by decide +kernel

end Laser.RegionCredits

namespace Laser.RegionCredits

-- @ref LLP 0049.014.002#countdown-dependencies — a full certificate
-- for a loop of (w2 & 3) steps. A jump to the normalization skips
-- only the mask producer. Its target and the reported edge agree.
private def maskedLoop (jump := 1) (mid := 0x53007c84) (use := 0x8a050042)
    (mask := 3) (origin := 1) (finish := 4) (norm := 0x53007c42) :=
  let ws : Words := [0x14000000+jump,0xd2800065,norm,mid,use,
    0xb40000a2,0xf1000442,0x4f00e400,0x54ffffc1,0xd65f03c0,0xd65f03c0]
  let site := fun (es : List Edge) (positive : List Nat) (dec : Nat) =>
    Site.mk ⟨dec,16,0,0,0,es⟩ positive
  let next := fun pc => site [(pc,[])] [] 16
  let code := [next jump,next 2,next 3,next 4,next 5,
    site [(10,[]),(6,[2])] [] 16,site [(7,[])] [2] 2,
    next 8,site [(6,[2]),(9,[])] [] 16,site [] [] 16,site [] [] 16]
  validImage ws [] [⟨2,2,2,1,some 2,mask,11,.masked origin finish⟩]
    [] ⟨[],[],[],[],[],[]⟩ code [⟨32,[(2,4)],[7,6,5,4,3,2,0,3,2,1,1],[]⟩]

example : maskedLoop 1 && maskedLoop 1 (use := 0x8a0200a2) &&
    maskedLoop 1 (mid := 0x4f00e405) := by decide +kernel
example : !maskedLoop 2 && !maskedLoop 3 && !maskedLoop 4 && !maskedLoop 5 &&
    !maskedLoop 1 (mid := 0xd28000e5) && !maskedLoop 1 (mid := 0xd28000e2) &&
    !maskedLoop 1 (norm := 0x53007c82) && !maskedLoop 1 (use := 0x8a040042) &&
    !maskedLoop 1 (mask := 7) && !maskedLoop 1 (origin := 3) &&
    !maskedLoop 1 (finish := 3) := by decide +kernel

end Laser.RegionCredits

namespace Laser.RegionCredits

-- Isolate the two-definition check. Other cursor and ownership rules
-- could independently refuse these instructions in a full certificate.
private def maskPath (mid : Nat) (cursor := 16) (move : Int := 0)
    (later := false) (back := false) :=
  let norm := 0x53007c62  -- lsr w2, w3, #0
  let val := 0xd2800065  -- mov x5, #3
  let words := (if later then [norm,val] else [val,norm]) ++
    [mid,0x8a050042,if back then 0x17fffffd else 0xd65f03c0]
  let step := fun (edges : List Edge) => Site.mk ⟨16,16,0,0,0,edges⟩ []
  let code := [step [(1,[])],step [(2,[])],
    Site.mk ⟨16,cursor,0,16,move,[(if mid == 0x14000002 then 4 else 3,[])]⟩ [],step [(4,[])],
    step (if back then [(1,[])] else [])]
  let source := if later then 1 else 0
  let c : Clock := ⟨2,3,2,1,some (1-source),3,5,.masked source 3⟩
  clockOK words c && maskFlow words code c source 3

-- LDP second result, UMOV destination and post-index base respectively.
example : [false,true].all (fun later =>
    maskPath 0xa9401801 0 0 later && !maskPath 0xa9401401 0 0 later &&
    maskPath 0x4e083c06 16 0 later && !maskPath 0x4e083c05 16 0 later &&
    maskPath 0x3cc104c0 6 16 later && !maskPath 0x3cc104a0 5 16 later &&
    !maskPath 0xa9400801 0 0 later && !maskPath 0x3cc10440 2 16 later &&
    !maskPath 0x14000002 16 0 later &&
    !maskPath 0x4e083c06 16 0 later true) := by decide +kernel

-- A write to the input before normalization destroys its entry value.
-- The same temporary becomes available after copying the input.
example : !clockOK [0xd2800063,0x53007c62,0x8a030042,0xd65f03c0]
    ⟨2,3,2,1,some 1,3,4,.masked 0 2⟩ &&
    clockOK [0x53007c62,0xd2800063,0x8a030042,0xd65f03c0]
    ⟨2,3,2,1,some 0,3,4,.masked 1 2⟩ := by decide +kernel

end Laser.RegionCredits
