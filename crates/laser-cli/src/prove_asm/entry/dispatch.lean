-- @ref LLP 0049.019.004#revision — conditional control evidence.
-- The reaching alternatives, flag refinements, source labels and input
-- ranges come from the inspector. Replay the operands and prove the
-- destination for every such alternative, at any aligned load address.
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000
namespace Laser.Dispatch

def zeros (x : Nat) := if x = 0 then 32 else 31 - x.log2

theorem decreasing {x y : Nat} (h : x ≤ y) : zeros y ≤ zeros x := by
  by_cases e : x = 0
  · simp [e, zeros]
    split <;> omega
  have f : y ≠ 0 := by omega
  have m : x.log2 ≤ y.log2 :=
    (Nat.le_log2 f).mpr (Nat.le_trans ((Nat.le_log2 e).mp (Nat.le_refl _)) h)
  simp only [zeros, ite_eq_right e, ite_eq_right f]
  omega

abbrev Words := List Nat
def atPc (ws : Words) (pc : Nat) := ws[pc]?.getD 0
def rn (w : Nat) := w / 32 % 32
def rm (w : Nat) := w / 65536 % 32

def literal (w d n : Nat) : Bool :=
  w < 2^32 && w &&& 0x7f800000 == 0x52800000 && (w ≥ 2^31 || w / 4194304 % 2 == 0) &&
  w % 32 == d && d < 18 &&
  n == (w / 32 % 65536) * 2^(16 * (w / 2097152 % 4)) && n < 2^32

inductive Index where
  | constant (pc value : Nat)
  | mask (pc src mov value : Nat) (left : Bool)
  | count (pc src lo hi : Nat)

def Index.decode (ws : Words) (reg : Nat) : Index → Bool
  | .constant p n => literal (atPc ws p) reg n
  | .count p src lo hi =>
    let w := atPc ws p
    w == 0x5ac01000 + src*32 + reg && src < 18 && lo ≤ hi && hi < 2^32
  | .mask p src mov n left =>
    let w := atPc ws p
    w &&& 0xffe0fc00 == 0x0a000000 && w % 32 == reg &&
    (if left then rm w else rn w) == src &&
    literal (atPc ws mov) (if left then rn w else rm w) n

inductive Step where
  | move (pc : Nat)
  | choose (pc : Nat) (left : Bool)
  | add (pc : Nat) (index : Index) (shift : Nat)

def Step.pc : Step → Nat
  | .move p | .choose p _ | .add p _ _ => p

def Step.decode (ws : Words) (reg : Nat) (s : Step) : Bool :=
  let w := atPc ws s.pc
  match s with
  | .move _ => w &&& 0xffe0ffe0 == 0xaa0003e0 && rm w == reg
  | .choose _ left =>
    w &&& 0xffe00c00 == 0x9a800000 && rn w < 18 && rm w < 18 && (if left then rn w else rm w) == reg
  | .add _ index shift =>
    w &&& 0xffe00000 == 0x8b000000 && rn w == reg && rm w < 18 &&
    w / 1024 % 64 == shift && shift ≤ 12 && index.decode ws (rm w)

def chain (ws : Words) (outReg reg : Nat) : List Step → Bool
  | [] => reg == outReg
  | s :: tail =>
    let d := atPc ws s.pc % 32
    d < 18 && s.decode ws reg && chain ws outReg d tail

-- Each sample is the scalar operand read at the indicated definition.
abbrev Samples := Nat → Nat

def Index.premise (x : Samples) : Index → Prop
  | .count p _ lo hi => lo ≤ x p ∧ x p ≤ hi
  | _ => True

def Index.eval (x : Samples) : Index → Nat
  | .count p _ _ _ => zeros (x p)
  | .constant _ n => n
  | .mask p _ _ n _ => x p &&& n

def Index.bounds : Index → Nat × Nat
  | .count _ _ lo hi => (zeros hi, zeros lo)
  | .constant _ n => (n,n)
  | .mask _ _ _ n _ => (0,n)

def Index.values (i : Index) :=
  (List.range (i.bounds.2 + 1 - i.bounds.1)).map (i.bounds.1 + ·)

theorem Index.member (i : Index) (x : Samples) (h : i.premise x) :
    i.eval x ∈ i.values := by
  have h' : i.bounds.1 ≤ i.eval x ∧ i.eval x ≤ i.bounds.2 := by
    cases i with
    | count => exact ⟨decreasing h.2, decreasing h.1⟩
    | constant => exact ⟨Nat.le_refl _, Nat.le_refl _⟩
    | mask => exact ⟨Nat.zero_le _, Nat.and_le_right⟩
  exact List.mem_map.mpr ⟨i.eval x - i.bounds.1, List.mem_range.mpr (by omega), by omega⟩

def Step.premise (x : Samples) : Step → Prop
  | .add _ i _ => i.premise x
  | _ => True

def Step.delta (x : Samples) : Step → Nat
  | .add _ i shift => i.eval x * 2^shift
  | _ => 0

def Step.values : Step → List Nat
  | .add _ i shift => i.values.map (· * 2^shift)
  | _ => [0]

theorem Step.member (s : Step) (x : Samples) (h : s.premise x) :
    s.delta x ∈ s.values := by
  cases s with
  | add p i k => exact List.mem_map.mpr ⟨_, i.member x h, rfl⟩
  | _ => exact List.mem_cons_self

def sums : List Step → List Nat
  | [] => [0]
  | s :: tail => s.values.flatMap fun v => (sums tail).map (v + ·)

def evaluate (x : Samples) : List Step → Nat
  | [] => 0
  | s :: tail => s.delta x + evaluate x tail

theorem sound (ss : List Step) (x : Samples) (h : ∀ s ∈ ss, s.premise x) :
    evaluate x ss ∈ sums ss := by
  induction ss with
  | nil => exact List.mem_cons_self
  | cons s tail ih =>
    exact List.mem_flatMap.mpr ⟨_, s.member x (h s List.mem_cons_self),
      List.mem_map.mpr ⟨_, ih (fun t ht => h t (List.mem_cons_of_mem _ ht)), rfl⟩⟩

structure Route where
  adr : Nat
  steps : List Step

def Route.base (ws : Words) (r : Route) : Int :=
  let w := atPc ws r.adr
  let imm := w / 32 % 524288 * 4 + w / 536870912 % 4
  (4 * r.adr + imm : Nat) - (if imm < 1048576 then 0 else 2097152 : Int)

def Route.decode (ws : Words) (reg : Nat) (r : Route) : Bool :=
  let w := atPc ws r.adr
  w &&& 0x9f000000 == 0x10000000 && w % 32 < 18 && chain ws reg (w%32) r.steps

def Route.bytes (ws : Words) (r : Route) : List Int :=
  (sums r.steps).map fun (k : Nat) => r.base ws + (↑k : Int)

structure Jump where
  pc : Nat
  targets : List Nat
  routes : List Route

-- Rust supplies predecessors and integer write masks. Check that
-- every incoming alternative has evidence and every needed definition
-- survives to the use. A cyclic dependency needs an induction proof.
abbrev Flow := List (List Nat × Nat)

def writes (g : Flow) (pc reg : Nat) : Bool :=
  ((g[pc]?.getD ([],0)).2 >>> reg) % 2 == 1

def previous (g : Flow) (pc : Nat) :=
  if pc == 0 then [] else (g[pc]?.getD ([],0)).1

def uniqueDef (g : Flow) (reg producer : Nat) : Nat → Nat → Bool
  | 0, _ => false
  | n+1, pc =>
    let ps := previous g pc
    !ps.isEmpty && ps.all fun p =>
      if writes g p reg then p == producer else uniqueDef g reg producer n p

def Index.live (g : Flow) (ws : Words) (usePc : Nat) (i : Index) : Bool :=
  let live := uniqueDef g (rm (atPc ws usePc))
  match i with
  | .constant pc _ | .count pc _ _ _ => live pc ws.length usePc
  | .mask pc _ mov _ left =>
    let w := atPc ws pc
    live pc ws.length usePc &&
    uniqueDef g (if left then rn w else rm w) mov ws.length pc

-- Peel a transfer from every alternative ending at this definition.
-- For a select, require both input arms even if their images overlap.
abbrev Back := Nat × List Step

def peel (g : Flow) (ws : Words) (pc : Nat) (left : Bool) (rs : List Back) : List Back :=
  rs.filterMap fun (origin,steps) => do
    let s :: tail := steps | none
    guard (s.pc == pc)
    match s with
    | .choose _ side => guard (left == side)
    | .add _ i _ => guard (i.live g ws pc)
    | .move _ => pure ()
    return (origin,tail)

def completeFlow (g : Flow) (ws : Words) : Nat → Nat → Nat → List Back → Bool
  | 0, _, _, _ => false
  | n+1, pc, reg, rs =>
    let ps := previous g pc
    !rs.isEmpty && !ps.isEmpty && ps.all fun p =>
      let back := completeFlow g ws n p
      if !writes g p reg then back reg rs else
      let w := atPc ws p
      if w &&& 0x9f000000 == 0x10000000 then
        rs.any fun r => r.1 == p && r.2.isEmpty
      else if w &&& 0xffe00c00 == 0x9a800000 then
        back (rn w) (peel g ws p true rs) && back (rm w) (peel g ws p false rs)
      else
        back (if w &&& 0xffe0ffe0 == 0xaa0003e0 then rm w else rn w) (peel g ws p true rs)

def Jump.inputs (g : Flow) (ws : Words) (j : Jump) : Bool :=
  completeFlow g ws ws.length j.pc (rn (atPc ws j.pc))
    (j.routes.map fun r => (r.adr,r.steps.reverse))

def Jump.ok (ws : Words) (labels : List Nat) (j : Jump) : Bool :=
  let w := atPc ws j.pc
  (ws.all fun word => word < 2^32) && w &&& 0xfffffc1f == 0xd61f0000 && !j.routes.isEmpty &&
  j.routes.all fun r => r.decode ws (rn w) && (r.bytes ws).all fun b =>
    j.targets.any fun t => decide (t < ws.length ∧ labels.contains t = true ∧ b = ↑(4 * t : Nat))

def Jump.Covered (ws : Words) (labels : List Nat) (j : Jump) : Prop :=
  ∀ (r : Route) (_ : r ∈ j.routes) (base : Int) (x : Samples)
    (_ : ∀ s ∈ r.steps, s.premise x),
    r.decode ws (rn (atPc ws j.pc)) = true ∧
      ∃ t ∈ j.targets, t < ws.length ∧ labels.contains t = true ∧
      (base + (r.base ws + ↑(evaluate x r.steps))) % 2^64 = (base + ↑(4*t : Nat)) % 2^64

theorem covered {ws : Words} {labels : List Nat} {j : Jump} (h : j.ok ws labels = true) :
    j.Covered ws labels := by
  intro r mem base x inputs
  simp only [Jump.ok, Bool.and_eq_true, List.all_eq_true] at h
  have route := h.2 r mem
  have hit := route.2 _ (List.mem_map.mpr ⟨_, sound r.steps x inputs, rfl⟩)
  simp only [List.any_eq_true, decide_eq_true_eq] at hit
  obtain ⟨t, mt, limit, label, eq⟩ := hit
  exact ⟨route.1,t,mt,limit,label,by rw [eq]⟩
