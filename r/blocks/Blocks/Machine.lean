import Blocks.Arm
import Blocks.KeptSound
import Blocks.Read
import Blocks.Print
/-!
# A loop in machine code

`r/asm.py` lays the words out like this, and here each of them is looked at again, so nobody has to trust it or the assembler:

    enter                                                                   a jump out of here goes to REFUSE
    TOP    the block                                                        a jump goes to LEAVE, which gives up, or to a way out
           left -= 1, and to TOP unless that is 0
    LEAVE  leave, and to END
           each way out, then `how = 1`, and to END
    REFUSE how = 2
    END

Then it becomes a `Kept`, which is what gets judged. **This part is trusted:** that running the words is running the steps in that order. The
tests run such loops on the machine and compare.
-/
namespace Blocks

/-! ## With the rest of the loop -/

/-- One machine code for blocks of some size. -/
structure Asm (Γ : Sig) where
  asm : Kept Γ
  hints : Hints Γ
  early : Bool                                                       -- one more block does the end, and may look at some turns again

/-- As many blocks as fit, and `rest` for whatever is left. Where a block gives up, the plain `loop` does its turns: that is rare, and so the code for it is there only once. -/
def Asm.does (a : Asm Γ) (junk : Nat → Tmp Γ) (lo : Nat) (loop rest : Does Γ) : Does Γ :=
  kept a.asm junk loop (if a.early then last lo a.asm.k (a.asm.one junk) rest else rest)

/-- Machine code from the largest blocks on, and then `loop`. -/
structure Full (Γ : Sig) where
  loop : Loop Γ
  asms : List (Asm Γ)

def through (loop : Does Γ) (junk : Nat → Tmp Γ) (lo : Nat) : List (Asm Γ) → Does Γ
  | [] => loop
  | a :: r => a.does junk lo loop (through loop junk lo r)

/-- **This is what runs.** `junk` is what is in the registers whenever a machine code begins. -/
def Full.run (a : Full Γ) (junk : Nat → Tmp Γ) (n lo : Nat) (σ : St Γ) : St Γ := through (fun n i σ => a.loop.run n i σ) junk lo a.asms n lo σ

def Asm.ok (a : Asm Γ) (body : List (Step Γ)) (certs : List String × List String) : Bool :=
  a.asm.ok a.hints body certs.1 certs.2 && (!a.early || still body)

def Full.ok (a : Full Γ) (certs : List (List String)) (more : List (List String × List String)) : Bool :=
  a.loop.ok certs && a.asms.length == more.length && (a.asms.zip more).all fun (x, c) => x.ok a.loop.body c

theorem through_right {body : List (Step Γ)} {loop : Does Γ} {lo : Nat} (h : Right lo body loop) (junk : Nat → Tmp Γ) :
    ∀ (l : List (Asm Γ)) (more : List (List String × List String)), l.length = more.length → ((l.zip more).all fun (x, c) => x.ok body c) = true →
      Right lo body (through loop junk lo l)
  | [], _, _, _ => h
  | a :: r, [], hl, _ => by simp at hl
  | a :: r, c :: more, hl, ha => by
    simp only [List.zip_cons_cons, List.all_cons, Bool.and_eq_true] at ha
    have rest := through_right h junk r more (by simpa using hl) ha.2
    have hc := ha.1
    simp only [Asm.ok, Bool.and_eq_true] at hc
    have ok := kept_ok hc.1
    refine kept_right ok junk h ?_
    split
    · next he => exact claim3 lo a.asm.k _ body _ (one_ok ok junk) (by simpa [he] using hc.2) rest
    · exact rest

/-- 6. **If the judge says yes, a loop with machine code in it does what the plain loop does,** whatever was in the registers. -/
theorem claim6 (a : Full Γ) (certs : List (List String)) (more : List (List String × List String)) (h : a.ok certs more = true) (junk : Nat → Tmp Γ)
    (n lo : Nat) (σ : St Γ) : Same (a.run junk n lo σ) (turns a.loop.body n lo σ) := by
  simp only [Full.ok, Bool.and_eq_true, beq_iff_eq] at h
  have rest : Right lo a.loop.body fun n i σ => a.loop.run n i σ := fun n i σ _ _ => claim5 a.loop certs h.1.1 n i σ
  exact through_right rest junk a.asms more h.1.2 h.2 n lo σ (Nat.le_refl _) ⟨σ, by simp [turns]⟩

/-! ## From words -/

namespace Arm
variable {Γ : Sig}

inductive Input
  | var (x : Nat) | ptr (p : Nat) | start (p : Nat) | idx | left | how | val
  deriving DecidableEq, Repr

structure Code (Γ : Sig) where
  k : Nat
  most : Nat
  ins : List (Nat × Input)
  enter : Nat
  block : Nat
  leave : Nat
  ways : List Nat
  words : Array Nat
  keep : List (Nat × Ex Γ 1)
  early : Bool

def Code.reg (c : Code Γ) (i : Input) : Nat := ((c.ins.find? (·.2 = i)).map (·.1)).getD 31

def Code.top (c : Code Γ) : Nat := c.enter
def Code.leaves (c : Code Γ) : Nat := c.top + c.block + 2
/-- Where each way out begins, and then where `REFUSE` is. -/
def Code.outs (c : Code Γ) : List Nat := (c.ways.foldl (fun (l, at') n => (l ++ [at' + n + 2], at' + n + 2)) ([c.leaves + c.leave + 1], c.leaves + c.leave + 1)).1
def Code.refuse (c : Code Γ) : Nat := c.outs.getLastD 0
def Code.stop (c : Code Γ) : Nat := c.refuse + 1

/-- What is in the registers where a part begins. Those in `lost` may hold an address by then, and nobody may take that for the number that was there before. -/
def Code.at' (c : Code Γ) (leaving : Bool) (lost : List Nat) : Array At :=
  (fun a : Array At => (lost.filter fun r => a.getD r .own = .data).foldl (·.setIfInBounds · .lost) a) <| c.ins.foldl (fun a (r, i) => a.setIfInBounds r (match i with
    | .var _ | .val => .data
    | .ptr p => if leaving then .own else .ptr p 0
    | .start p => if leaving then .own else .start p
    | .idx => if leaving then .own else .idx 0
    | .left | .how => .own)) (((Array.replicate 31 .data).set! 18 .own).set! 29 .own |>.set! 30 .own)

/-- Words from `at'` on. A jump is for `jump`, which gets the condition and where it goes. -/
def section' (c : Code Γ) (at' n : Nat) (jump : Ex Γ 1 → Nat → M Γ Unit) : M Γ Unit := do
  for j in List.range n do
    let w := c.words.getD (at' + j) 0
    try
      match jumps w with
      | some (e, far) => jump (← e) (at' + j + far).toNat
      | none => one w
    catch e => throw s!"{at' + j}: {e}"

def nowhere (_ : Ex Γ 1) (_ : Nat) : M Γ Unit := throw "no jump from here"
def giveUp (e : Ex Γ 1) : M Γ Unit := emit (.need (lit 1 1) 0 (inv e))

def vars' (c : Code Γ) : List (Nat × Nat) := c.ins.filterMap fun | (r, .var x) => some (r, x) | _ => none

def entering (c : Code Γ) : M Γ Unit := do
  for (r, x) in vars' c do emit (.tmp (← number r) 1 (.cut 0 _ (.cut 0 64 (.var x : Ex Γ (Γ.var x)))))
  section' c 0 c.enter fun e to => if to = c.refuse then giveUp e else throw "a jump to somewhere else"

/-- The registers get a second home, and from there on it is as if the jump was taken. -/
def wayOut (c : Code Γ) (e : Ex Γ 1) (from' count : Nat) : M Γ Unit := do
  let e ← name 1 e
  for r in List.range mark do emit (.tmp (base + bank + r) (if r < 31 ∨ r ≥ 63 then 1 else 16) (.cut 0 _ (.tmp (base + r) : Ex Γ _)))
  let was ← get
  set { was with on := e, wrote := [] }
  let v ← withReader (fun _ r => base + bank + r) (do section' c from' count nowhere; getX 64 (c.reg .val))
  emit (.ret e (.cut 0 _ v))
  modify fun t => { t with at' := was.at', flags := was.flags, on := was.on, wrote := was.wrote, outside := t.wrote ++ was.outside }

def turning (c : Code Γ) : M Γ Unit := do
  section' c c.top c.block fun e to => do
    if to = c.leaves then return ← giveUp e
    for (n, j) in c.ways.zipIdx do if c.outs.getD j 0 = to then return ← wayOut c e to n
    throw "a jump to somewhere else"
  -- What moves has moved by a whole block.
  for (r, i) in c.ins do
    let is := (← get).at'.getD r .own
    match i with
    | .ptr p => unless is = .ptr p (c.k * (Γ.mem p / 8) : Nat) do throw s!"x{r} has to be {c.k} elements further on after a block"
    | .idx => unless is = .idx c.k do throw s!"x{r} has to be {c.k} more after a block"
    | .start p => unless is = .start p do throw s!"x{r} has to stay the start of its piece"
    | _ => pure ()

def leaving (c : Code Γ) : M Γ Unit := do
  section' c c.leaves c.leave nowhere
  for (r, x) in vars' c do emit (.set (lit 1 1) x (.cut 0 _ (← getX 64 r)))

/-- The words that aren't the author's have to be exactly these. The first way to count leaves nothing of the flags. -/
def Code.control (c : Code Γ) : Except String Bool := do
  let l := c.reg .left; let h := c.reg .how; let stop := c.stop
  let word (n : Nat) := c.words.getD n 0
  let back := (c.top : Int) - (c.leaves - 1 : Nat)
  let far := (BitVec.ofInt 19 back).toNat <<< 5
  let toEnd (n : Nat) := 0x14000000 + (stop - n)
  let mark := word (c.leaves - 2); let jump := word (c.leaves - 1)
  let count := 0x400 + l <<< 5 + l
  let flags ← if mark = 0xF1000000 + count ∧ jump = 0x54000001 + far then pure false
    else if mark = 0xD1000000 + count ∧ jump = 0xB5000000 + far + l then pure true
    else throw "the end of the block isn't as it has to be"
  unless word (c.leaves + c.leave) = toEnd (c.leaves + c.leave) do throw "the end of `leave` isn't as it has to be"
  for (n, at') in c.ways.zip c.outs do
    unless word (at' + n) = 0x52800020 + h ∧ word (at' + n + 1) = toEnd (at' + n + 1) do throw "the end of a way out isn't as it has to be"
  unless word c.refuse = 0x52800040 + h ∧ c.words.size = stop do throw "the end isn't as it has to be"
  for (r, i) in c.ins do
    if r ≥ 29 ∨ r = 18 ∨ (c.ins.filter (·.1 = r)).length ≠ 1 ∨ (c.ins.filter (·.2 = i)).length ≠ 1 then throw s!"x{r} for two things, or for one of the system's"
  unless l < 29 ∧ h < 29 ∧ c.reg .val < 29 ∧ c.k > 0 ∧ c.most > 0 do throw "something is missing"
  return flags

/-- What is judged, and the registers that change. -/
def Code.kept (c : Code Γ) : Except String (Kept Γ × Hints Γ × List Nat) := do
  let flags ← c.control
  let run (what : M Γ Unit) (bank' : Nat → Nat) (s : S Γ) : Except String (S Γ) := return (← (what bank').run s).2
  let main := fun r => base + r
  let start : S Γ := { at' := c.at' false [], flags := false, memory := false }
  let e ← run (entering c) main start
  unless c.ins.all fun (r, i) => match i with | .ptr _ | .start _ | .idx => e.at'.getD r .own = start.at'.getD r .data | _ => true do throw "an address moves before the first block"
  let lost := e.addresses ++ (← run (turning c) main { at' := c.at' false [], flags }).addresses
  let b ← run (turning c) main { at' := c.at' false lost, flags }
  let l ← run (leaving c) main { at' := c.at' true lost, flags, memory := false }
  -- Registers that no block changes are what `enter` made them. The others are worked out aside, for whoever needs them on the way.
  let same (r : Nat) := (e.wrote.contains r || (vars' c).any (·.1 = r)) && ! b.wrote.contains r
  let p ← run (entering c) (fun r => if r < 63 && same r then base + r else base + bank + r) start
  let wrote := (e.wrote ++ b.wrote ++ b.outside ++ l.wrote).eraseDups
  let steps := b.steps.reverse ++ [.tmp (base + mark) 1 (.cut 0 _ (add (.cut 0 64 (.tmp (base + mark) : Ex Γ _)) (lit 64 1)))]
  let reach := Blocks.reach 1 steps
  let reach := (reach.map (·.1)).eraseDups.map fun p => (p, ((reach.filter (·.1 = p)).map (·.2)).foldl max 0)
  return ({ k := c.k, most := c.most, base, count := bank, reach
            enter := e.steps.reverse ++ [.tmp (base + mark) 1 (.cut 0 _ (lit 64 0))], block := steps, leave := l.steps.reverse },
          { pre := p.steps.reverse.filter fun | .tmp .. => true | _ => false, keep := c.keep }, wrote)

/-! ## As C -/

/-- Is there a jump to `to` among these words? Where there is none, C needs no question about it. -/
def Code.leads (c : Code Γ) (from' count to : Nat) : Bool := (List.range count).any fun j =>
  match (jumps (Γ := Γ) (c.words.getD (from' + j) 0)) with
  | some (_, far) => (from' + j + far).toNat = to
  | none => false

def hex (n : Nat) : String := let s := String.ofList (Nat.toDigits 16 n); "0x" ++ "".pushn '0' (8 - s.length) ++ s

/-- The lowest `w` bits of a register. C would take any number but 0 for `true`. -/
def lowest (w r : Nat) : Except String String := do if w = 1 then return s!"(bool)(x{r}_ & 1)" else return s!"({← ctype w})x{r}_"

/-- The function `name`, which calls `rest` for what the machine code leaves over, and `loop` for a block that gave up.
`all` says that every turn that is left finds its elements. It is asked once, by the `first` function, because `i + n` stays the same from then on. A block that looks no further than its own turns
then has room. -/
def Code.print (c : Code Γ) (a : Kept Γ) (wrote : List Nat) (first last : Bool) (name rest loop : String) (vars mems : Nat) : Except String String := do
  let all := List.range vars
  let commas := ", ".intercalate
  let params ← (all.mapM fun x => return s!"{← ctype (Γ.var x)} *v{x}_" : Except String (List String))
  let params := params ++ (← (List.range mems).mapM fun p => do element (Γ.mem p); return s!"u{Γ.mem p}_ *restrict m{p}, u64 len{p}") ++ [s!"{← ctype Γ.ret} *ret"]
  let args := all.map (s!"v{·}_") ++ (List.range mems).map (fun p => s!"m{p}, len{p}") ++ ["ret"]
  let pinned := (c.ins.map (·.1))
  let regs := c.ins.map fun (r, i) => s!"register u64 x{r}_ __asm__(\"x{r}\") = " ++ (match i with
    | .var x => s!"(u64)*v{x}_" | .ptr p => s!"(u64)(m{p} + i)" | .start p => s!"(u64)m{p}" | .idx => "i" | .left => "*left" | .how | .val => "0") ++ ";"
  let names := wrote.filterMap fun r => if r < 31 then (if pinned.contains r then none else some s!"\"x{r}\"") else some s!"\"v{r - 31}\""
  let text := c.words.toList.map fun w => s!"\".inst {hex w}\\n\""
  let sets ← (vars' c).mapM fun (r, x) => return s!"*v{x}_ = {← lowest (Γ.var x) r};"
  let room := a.reach.map fun (p, r) => (if r ≤ c.k then "if (all) ; else " else "") ++ s!"if ({r} > len{p} || at > len{p} - {r}) m = 0; else if ((len{p} - {r} - at) / {c.k} + 1 < m) m = (len{p} - {r} - at) / {c.k} + 1;"
  let call := s!"{rest}(i, n, {if last then "" else "lo, all, "}{commas args})"
  let known := " && ".intercalate ("1" :: (List.range mems).map fun p => s!"n <= len{p} && i <= len{p} - n")
  let more := if first then "" else "u64 lo, int all, "
  let gives ← lowest Γ.ret (c.reg .val)
  let refuses := c.leads 0 c.enter c.refuse
  let quits := c.leads c.top c.block c.leaves
  let whole := (2 ^ 32 - 1) / c.k ≤ c.most                           -- `n` is a `u32` in S, so this many blocks are never too many
  let once := whole && !quits                                        -- after them no block fits any more
  return "\n".intercalate (["#if defined(__aarch64__) && defined(__APPLE__) && !defined ALL_SEEN", s!"static INLINE u32 asm_{name}(u64 i, u64 *left, {commas params}) \{"] ++ regs
    -- The label is how `asm.py` finds each copy in the finished library. It begins nothing new for the linker.
    ++ [s!"__asm__ volatile(\".alt_entry _asm_{name}.%=\\n_asm_{name}.%=:\\n\""] ++ text
    ++ [": " ++ commas (pinned.map fun r => s!"\"+r\"(x{r}_)"), ": : " ++ commas (names ++ ["\"cc\"", "\"memory\""]) ++ ");",
        if c.ways.isEmpty then "" else s!"if (x{c.reg .how}_ == 1) \{ *ret = {gives}; return 1; }",
        if refuses then s!"if (RARE(x{c.reg .how}_ == 2)) return 2;" else ""] ++ sets ++ [if quits then s!"*left = x{c.reg .left}_;" else "*left = 0;", "return 0;", "}",
        s!"static INLINE u32 {name}(u64 i, u64 n, {more}{commas params}) \{", if first then s!"const u64 lo = i; const int all = {known};" else "",
        "for (;;) {", s!"u64 at = i, m = n / {c.k};"]
    -- The last turns, less than a block, as a block that begins earlier. Only one place calls the machine code, so that C puts it there.
    ++ [if c.early then s!"if (m == 0) \{ if (n == 0 || i + n - lo < {c.k}) break; at = i + n - {c.k}; m = 1; }" else "if (m == 0) break;"]
    ++ (if whole then [] else [s!"if (m > {c.most}) m = {c.most};"]) ++ room
    ++ ["if (m == 0) break;", "u64 left = m;", s!"const u32 how = asm_{name}(at, &left, {commas args});", "if (how == 1) return 1;", "if (how == 2) break;",
        if c.early then "if (at != i) { if (left) break; return 0; }" else "", s!"i += (m - left) * {c.k}; n -= (m - left) * {c.k};",
        s!"if (RARE(left)) \{ const u32 r = {loop}(i, {c.k}, {commas args}); if (r) return r; i += {c.k}; n -= {c.k}; }", if once && !c.early then "break; }" else "}", "(void)lo;",
        s!"return {call};", "}", "#else", s!"static INLINE u32 {name}(u64 i, u64 n, {more}{commas params}) \{ {if first then "const u64 lo = i; const int all = 0; " else ""}return {call}; }", "#endif", ""])

/-! ## Read -/

def input : P (Nat × Input) := do
  let r ← num
  match ← word with
  | "var" => return (r, .var (← num)) | "ptr" => return (r, .ptr (← num)) | "start" => return (r, .start (← num))
  | "idx" => return (r, .idx) | "left" => return (r, .left) | "how" => return (r, .how) | "val" => return (r, .val)
  | w => throw s!"{w} is nothing that a register holds at the start"

def times (n : Nat) (p : P α) : P (List α) := (List.replicate n ()).mapM fun _ => p

partial def codes (Γ : Sig) : P (List (Code Γ)) := do
  if (← get).isEmpty then return []
  expect "arm"; let k ← num; let most ← num
  expect "in"; let ins ← times (← num) input
  expect "code"; let enter ← num; let block ← num; let leave ← num; let ways ← times (← num) num
  expect "words"; let words ← times (← num) num
  expect "keep"; let keep ← times (← num) do let n ← num; return (n, ← bit Γ)
  expect "early"; let early ← num
  return { k, most, ins, enter, block, leave, ways, words := words.toArray, keep, early := early = 1 } :: (← codes Γ)

end Arm
end Blocks
