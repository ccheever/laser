#!/usr/bin/env bash
set -euo pipefail
ulimit -t 25
cp vendor/base/order.lsrk shared/
cd shared
case "${1:-nodes}" in
    nodes) cat nodes_api.lsrk oracle/nodes.lsrk > cases.lsrk ;;
    frame) cat frame_api.lsrk oracle/frame.lsrk > cases.lsrk ;;
    rows) cat rows_api.lsrk oracle/rows.lsrk > cases.lsrk ;;
    modal) cat modal_api.lsrk oracle/modal.lsrk > cases.lsrk ;;
    faces) cat faces_api.lsrk oracle/faces.lsrk > cases.lsrk ;;
    visits) cat visits_api.lsrk oracle/visits.lsrk > cases.lsrk ;;
    measurer) cat measurer_api.lsrk oracle/measurer.lsrk > cases.lsrk ;;
    envguard) cat envguard_api.lsrk oracle/envguard.lsrk > cases.lsrk ;;
    traversal) { sed '1s/$/, ah_traversal_room/' traversal_api.lsrk; cat oracle/traversal.lsrk; } > cases.lsrk ;;
    drive) cat drive_api.lsrk oracle/drive.lsrk > cases.lsrk ;;
    binding) cat binding_api.lsrk oracle/binding.lsrk > cases.lsrk ;;
    commits) { head -1 commits_api.lsrk; python3 oracle/motiontype.py commits; tail -n +2 commits_api.lsrk; cat oracle/commits.lsrk; } > cases.lsrk ;;
    haptics) { head -1 haptics_api.lsrk; python3 oracle/motiontype.py haptics; tail -n +2 haptics_api.lsrk; cat oracle/haptics.lsrk; } > cases.lsrk ;;
    appslot) cat appslot_api.lsrk oracle/appslot.lsrk > cases.lsrk ;;
    wakebox) cat wakebox_api.lsrk oracle/wakebox.lsrk > cases.lsrk ;;
    hook) cat hook_api.lsrk oracle/hook.lsrk > cases.lsrk ;;
    active) { sed '1s/$/, ah_slots_room/' active_api.lsrk; cat oracle/active.lsrk; } > cases.lsrk ;;
    continuations) cat continuations_api.lsrk oracle/continuations.lsrk > cases.lsrk ;;
    scripts) cat scripts_api.lsrk oracle/scripts.lsrk > cases.lsrk ;;
    sequences) cat sequences_api.lsrk oracle/sequences.lsrk > cases.lsrk ;;
    exchanges) cat exchanges_api.lsrk oracle/exchanges.lsrk > cases.lsrk ;;
    delivery) cat delivery_api.lsrk oracle/delivery.lsrk > cases.lsrk ;;
    shaper) cat shaper_api.lsrk oracle/shaper.lsrk > cases.lsrk ;;
    invokers) { sed '1s/$/, ah_invokers_find, ah_invokers_room/' invokers_api.lsrk; cat oracle/invokers.lsrk; } > cases.lsrk ;;
    aborted) { sed '1s/$/, ah_aborts_room/' aborted_api.lsrk; cat oracle/aborted.lsrk; } > cases.lsrk ;;
    packets) { sed '1s/$/, ah_packets_fit/' packets_api.lsrk; cat oracle/packets.lsrk; } > cases.lsrk ;;
    clock) cat clock_api.lsrk oracle/clock.lsrk > cases.lsrk ;;
    pending) cat pending_api.lsrk oracle/pending.lsrk > cases.lsrk ;;
    loans) cat loans_api.lsrk oracle/loans.lsrk > cases.lsrk ;;
    flags) cat flags_api.lsrk oracle/flags.lsrk > cases.lsrk ;;
    retained) cat retained_api.lsrk oracle/retained.lsrk > cases.lsrk ;;
    names) { sed '1s/$/, ah_names_plan/' names_api.lsrk; cat oracle/names.lsrk; } > cases.lsrk ;;
    paragraph) cat paragraph_api.lsrk oracle/paragraph.lsrk > cases.lsrk ;;
    handle) cat handle_api.lsrk oracle/handle.lsrk > cases.lsrk ;;
    accent) cat accent_api.lsrk oracle/accent.lsrk > cases.lsrk ;;
    arm) { head -1 arm_api.lsrk; python3 oracle/deadline.py; tail -n +2 arm_api.lsrk; cat oracle/arm.lsrk; } > cases.lsrk ;;
    error) { head -1 error_api.lsrk; python3 oracle/labels.py; tail -n +2 error_api.lsrk; cat oracle/error.lsrk; } > cases.lsrk ;;
    *) exit 2 ;;
esac
"$LASER" build cases.lsrk --release --lean --target=wasm32 -o cases.wasm
node oracle/tests.js
