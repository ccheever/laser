import SInline.Names

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — kernel-check expansion and freshness at every selected site.
namespace SInline.Sites
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def emit00 : Call := emitSites[0]
def emit00Plan : Plan := inline_plan% emit00
theorem emit00_plan : plan emit00 = some emit00Plan := by snapshot_rfl
theorem emit00_expansion : emit00.expanded = emit00Plan.code := by snapshot_rfl
theorem emit00_names : Function.Injective emit00Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem emit00_snapshots_fresh : ∀ pair ∈ emit00Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ emit00Plan.snapshots.map Prod.fst := by decide +kernel

theorem emit00_snapshots_unique : (emit00Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem emit00_returns : Cps.supported emit00Plan.destinations.length emit00Plan.body := by decide +kernel

def emit01 : Call := emitSites[1]
def emit01Plan : Plan := inline_plan% emit01
theorem emit01_plan : plan emit01 = some emit01Plan := by snapshot_rfl
theorem emit01_expansion : emit01.expanded = emit01Plan.code := by snapshot_rfl
theorem emit01_names : Function.Injective emit01Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem emit01_snapshots_fresh : ∀ pair ∈ emit01Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ emit01Plan.snapshots.map Prod.fst := by decide +kernel

theorem emit01_snapshots_unique : (emit01Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem emit01_returns : Cps.supported emit01Plan.destinations.length emit01Plan.body := by decide +kernel

def emit02 : Call := emitSites[2]
def emit02Plan : Plan := inline_plan% emit02
theorem emit02_plan : plan emit02 = some emit02Plan := by snapshot_rfl
theorem emit02_expansion : emit02.expanded = emit02Plan.code := by snapshot_rfl
theorem emit02_names : Function.Injective emit02Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem emit02_snapshots_fresh : ∀ pair ∈ emit02Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ emit02Plan.snapshots.map Prod.fst := by decide +kernel

theorem emit02_snapshots_unique : (emit02Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem emit02_returns : Cps.supported emit02Plan.destinations.length emit02Plan.body := by decide +kernel

def emit03 : Call := emitSites[3]
def emit03Plan : Plan := inline_plan% emit03
theorem emit03_plan : plan emit03 = some emit03Plan := by snapshot_rfl
theorem emit03_expansion : emit03.expanded = emit03Plan.code := by snapshot_rfl
theorem emit03_names : Function.Injective emit03Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem emit03_snapshots_fresh : ∀ pair ∈ emit03Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ emit03Plan.snapshots.map Prod.fst := by decide +kernel

theorem emit03_snapshots_unique : (emit03Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem emit03_returns : Cps.supported emit03Plan.destinations.length emit03Plan.body := by decide +kernel

def emit04 : Call := emitSites[4]
def emit04Plan : Plan := inline_plan% emit04
theorem emit04_plan : plan emit04 = some emit04Plan := by snapshot_rfl
theorem emit04_expansion : emit04.expanded = emit04Plan.code := by snapshot_rfl
theorem emit04_names : Function.Injective emit04Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem emit04_snapshots_fresh : ∀ pair ∈ emit04Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ emit04Plan.snapshots.map Prod.fst := by decide +kernel

theorem emit04_snapshots_unique : (emit04Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem emit04_returns : Cps.supported emit04Plan.destinations.length emit04Plan.body := by decide +kernel

def emit05 : Call := emitSites[5]
def emit05Plan : Plan := inline_plan% emit05
theorem emit05_plan : plan emit05 = some emit05Plan := by snapshot_rfl
theorem emit05_expansion : emit05.expanded = emit05Plan.code := by snapshot_rfl
theorem emit05_names : Function.Injective emit05Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem emit05_snapshots_fresh : ∀ pair ∈ emit05Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ emit05Plan.snapshots.map Prod.fst := by decide +kernel

theorem emit05_snapshots_unique : (emit05Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem emit05_returns : Cps.supported emit05Plan.destinations.length emit05Plan.body := by decide +kernel

def emit06 : Call := emitSites[6]
def emit06Plan : Plan := inline_plan% emit06
theorem emit06_plan : plan emit06 = some emit06Plan := by snapshot_rfl
theorem emit06_expansion : emit06.expanded = emit06Plan.code := by snapshot_rfl
theorem emit06_names : Function.Injective emit06Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem emit06_snapshots_fresh : ∀ pair ∈ emit06Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ emit06Plan.snapshots.map Prod.fst := by decide +kernel

theorem emit06_snapshots_unique : (emit06Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem emit06_returns : Cps.supported emit06Plan.destinations.length emit06Plan.body := by decide +kernel

def ident00 : Call := identSites[0]
def ident00Plan : Plan := inline_plan% ident00
theorem ident00_plan : plan ident00 = some ident00Plan := by snapshot_rfl
theorem ident00_expansion : ident00.expanded = ident00Plan.code := by snapshot_rfl
theorem ident00_names : Function.Injective ident00Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem ident00_snapshots_fresh : ∀ pair ∈ ident00Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ ident00Plan.snapshots.map Prod.fst := by decide +kernel

theorem ident00_snapshots_unique : (ident00Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem ident00_returns : Cps.supported ident00Plan.destinations.length ident00Plan.body := by decide +kernel

def punct00 : Call := punctSites[0]
def punct00Plan : Plan := inline_plan% punct00
theorem punct00_plan : plan punct00 = some punct00Plan := by snapshot_rfl
theorem punct00_expansion : punct00.expanded = punct00Plan.code := by snapshot_rfl
theorem punct00_names : Function.Injective punct00Plan.name := by
  apply Plan.injective
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem punct00_snapshots_fresh : ∀ pair ∈ punct00Plan.snapshots,
    ∀ name ∈ SInline.ReadSupport.used pair.2, name ∉ punct00Plan.snapshots.map Prod.fst := by decide +kernel

theorem punct00_snapshots_unique : (punct00Plan.snapshots.map Prod.fst).Nodup := by decide +kernel

theorem punct00_returns : Cps.supported punct00Plan.destinations.length punct00Plan.body := by decide +kernel

end SInline.Sites
