import SDscan.Split.Quote.Source
import SDscan.Split.Vacuity
import Std.Data.HashMap

/-! [inferred] Offline refutation search. Results propose concrete cases only;
none of this evaluator is used as a theorem or an axiom. Stores are flattened
into a finite map so long searches do not accumulate memory-function chains.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — a found case still requires an independent kernel replay.
-/
namespace SDscan.Split.Quote.Search
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

abbrev Writes := Std.HashMap Nat Byte

instance accessDecision (state : FragmentV1Machine.State) (event : Lower.Access) :
    Decidable (AccessAllowed state event) := by
  unfold FragmentV1Machine.AccessAllowed Region.NoWrap
  infer_instance


def input (bytes : Array Byte) (seed : Nat) : EntryInput :=
  {Vacuity.input with
    n := bytes.size
    tokenCapacity := 2*bytes.size+1
    source := Vacuity.input.source + BitVec.ofNat 64 (seed % 16)}

def memory (words : Array (BitVec 32)) (a : EntryInput) (bytes : Array Byte) (seed : Nat)
    (writes : Writes) : Mem := fun address =>
  match writes[address.toNat]? with
  | some byte => byte
  | none =>
    if a.source.toNat ≤ address.toNat && address.toNat < a.source.toNat+a.n+64 then
      bytes[address.toNat-a.source.toNat]?.getD 10
    else if a.imageBase.toNat ≤ address.toNat && address.toNat < a.imageBase.toNat+24420 then
      let offset := address.toNat-a.imageBase.toNat
      ((words[offset/4]?.getD 0) >>> (8*(offset%4))).setWidth 8
    else BitVec.ofNat 8 (seed+address.toNat)

def raw (words : Array (BitVec 32)) (a : EntryInput) (bytes : Array Byte) (seed : Nat) : Arm64.State := {
  pc := a.imageBase
  sp := 4294967296
  x := fun r => match r.val with
    | 0 => a.source | 1 => BitVec.ofNat 64 a.n | 2 => a.tokens
    | 3 => BitVec.ofNat 64 a.tokenCapacity | 4 => a.refusals
    | 5 => a.scratch | 6 => a.frames | 30 => 0
    | i => BitVec.ofNat 64 (seed*65537+i*104729)
  v := fun r => BitVec.ofNat 128 (seed*4294967291+r.val*18446744073709551557)
  mem := memory words a bytes seed {} }

structure Result where
  observation : Option Observation
  abi : Bool
  steps : Nat
  quoteEntries : Nat
  contextBad : Bool
  deriving Repr

def runCase (words : Array (BitVec 32)) (code : Array (Option Arm64.Instr))
    (codeLimit : Nat) (bytes : Array Byte) (seed : Nat) : Except String Result := Id.run do
  let a := input bytes seed
  let initial := raw words a bytes seed
  let mut state := initial
  let mut writes : Writes := {}
  let mut quotes := 0
  let mut bad := false
  for step in [:100000] do
    if state.pc == 0 then
      let initialized : Addr → Bool := fun address =>
        entryInitialized lexerS3 a address || writes.contains address.toNat
      let observation := observeChecked a state.mem initialized (state.x 0).toNat (state.x 1).toNat (state.x 2).toNat
      let abi := state.sp == initial.sp && state.x 30 == initial.x 30 &&
        (List.finRange 12).all (fun i => state.x ⟨18+i.val,by have := i.isLt; omega⟩ == initial.x ⟨18+i.val,by have := i.isLt; omega⟩) &&
        (List.finRange 8).all (fun i => state.v ⟨8+i.val,by have := i.isLt; omega⟩ == initial.v ⟨8+i.val,by have := i.isLt; omega⟩)
      return .ok ⟨observation,abi,step,quotes,bad⟩
    if state.pc.toNat < a.imageBase.toNat || a.imageBase.toNat+4*codeLimit ≤ state.pc.toNat then
      return .error s!"external PC {state.pc}"
    let offset := state.pc.toNat-a.imageBase.toNat
    if offset%4 != 0 || offset/4 ≥ codeLimit then return .error s!"bad PC {state.pc}"
    let instruction ← match code[offset/4]?.join with
      | some instruction => pure instruction
      | none => return .error s!"undecodable word {offset/4}"
    if offset/4 == 3669 then
      quotes := quotes+1
      bad := bad || state.x 6 != a.frames || state.mem.readLE (a.frames+0x47c8) 8 != a.source ||
        decide ((state.x 9).toNat > a.n) || state.x 21 != 0 ||
        state.mem.readLE (a.frames+0x49f0) 8 != a.imageBase+4*738
    let before := state
    let snapshot : FragmentV1Machine.Snapshot := ⟨initial,a,entryRegions lexerS3 a⟩
    let checkedState : FragmentV1Machine.State := ⟨before,
      (fun address => entryInitialized lexerS3 a address || writes.contains address.toNat),snapshot⟩
    for event in Lower.accesses instruction before do
      if !(decide (AccessAllowed checkedState event)) then
        return .error s!"unsafe data access at word {offset/4}"
    state := Arm64.exec instruction state
    for (address,width) in Arm64.Conformance.stores instruction before do
      for i in [:width] do
        let location := address+BitVec.ofNat 64 i
        if a.imageBase.toNat ≤ location.toNat && location.toNat < a.imageBase.toNat+24420 then
          return .error "store into image"
        writes := writes.insert location.toNat (state.mem location)
    state := {state with mem := memory words a bytes seed writes}
    if step%32 == 31 then
      let registers := (List.finRange 31).toArray.map state.x
      let vectors := (List.finRange 32).toArray.map state.v
      state := {state with x := fun r => registers[r.val]!, v := fun r => vectors[r.val]!}
  return .error "fuel exhausted"

def checkCase (oldWords newWords : Array (BitVec 32))
    (oldCode newCode : Array (Option Arm64.Instr)) (bytes : Array Byte) (seed : Nat) : IO Nat := do
  let old := runCase oldWords oldCode 4359 bytes seed
  let new := runCase newWords newCode 4423 bytes seed
  match old,new with
  | .ok old,.ok new =>
    if !old.abi || old.observation.isNone then return 0
    if old.observation != new.observation || !new.abi || old.contextBad then
      throw (IO.userError s!"CANDIDATE seed={seed} bytes={repr bytes} old={repr old} new={repr new}")
    return old.quoteEntries
  | .error _,_ => return 0
  | .ok old,.error failure =>
    if !old.abi || old.observation.isNone then return 0
    throw (IO.userError s!"TARGET FAILURE seed={seed} bytes={repr bytes} source={repr old} target={failure}")

def search (milliseconds : Nat) : IO Unit := do
  let oldWords := (before 2).words.toArray
  let newWords := (after 2).words.toArray
  let oldCode := oldWords.map Arm64.decode
  let newCode := newWords.map Arm64.decode
  let start ← IO.monoMsNow
  let mut cases := 0
  let mut quotes := 0
  for length in [0,1,2,15,16,17,31,32,33,63,64,65,127] do
    for closing in [#[],#[34],#[92],#[92,34],#[92,110],#[92,120],#[10],#[13,10]] do
      let bytes := #[34] ++ Array.replicate length (97 : Byte) ++ closing
      quotes := quotes+(← checkCase oldWords newWords oldCode newCode bytes cases)
      cases := cases+1
  for sample in [:2097152] do
    let ordinary :=  Array.replicate ((sample%4)*8) (97 : Byte)
    let bytes := #[34] ++ ordinary ++ #[BitVec.ofNat 8 (sample%128),BitVec.ofNat 8 (sample/128%128),
      BitVec.ofNat 8 (sample/16384%128),34,10]
    quotes := quotes+(← checkCase oldWords newWords oldCode newCode bytes sample)
    cases := cases+1
    if sample%100 == 0 then
      let now ← IO.monoMsNow
      IO.println s!"search cases={cases} quoteEntries={quotes} elapsedMs={now-start}"
      (← IO.getStdout).flush
      if now-start ≥ milliseconds then
        IO.println s!"SEARCH WINDOW COMPLETE cases={cases} quoteEntries={quotes}"
        return
  IO.println s!"SEARCH EXHAUSTED cases={cases} quoteEntries={quotes}"

#eval show IO Unit from do
  match ← IO.getEnv "QUOTE_SEARCH_MS" with
  | none => IO.println "Offline refutation search is disabled; set QUOTE_SEARCH_MS to run."
  | some text => search (text.toNat?.getD 60000)

end SDscan.Split.Quote.Search
