#pragma once
#include "Session.h"
#include "Origin.h"
#include "exact_world.h"
#include "exact_world_snapshot.h"
bool exact_clock_shown_set_surface_record(void *, const uint8_t *, size_t, const uint8_t *, size_t);
             bool exact_clock_shown_take_surface_message(void *, const uint8_t **, size_t *, const uint8_t **, size_t *);
const void *exact_worker_font_ref(void *, uint32_t, uint32_t);
#include "Carrier.h"
bool exact_worker_draft_ready(void *);
bool exact_mac_calls_idle(void *);
void *exact_mac_calls_start(const uint8_t *, size_t, const uint8_t *, size_t, const char *, void *, void (*)(void *, bool), void (*)(void *));
void exact_mac_calls_close(void *);
bool exact_worker_mac_calls_pump(void *, void *);
ExactIdentifierCursor *exact_origin_view_identifiers(void *, ExactIdentifierCursor *, void *, ExactIdentifierReceive);
bool exact_origin_view_live_clock(void *, double (*)(void));
bool exact_origin_view_deadline(void *, double, double *, double *);
bool exact_origin_view_wake(void *, double);
bool exact_origin_view_native(void *, const ExactSceneTarget *, uint32_t, uint64_t, const uint8_t *, size_t);
bool exact_origin_view_native_decision(void *, ExactSceneNativeDecision *);
bool exact_origin_view_acknowledge_dialogs(void *, const ExactSceneAcknowledgement *, void *, void (*)(void *, uint32_t, bool));
void exact_origin_view_set_presented_dialogs(void *, const uint32_t *, size_t);
void exact_worker_carrier_poll(void *, void *, void (*)(void *, void *), void (*)(void *, uint64_t));
const uint8_t *exact_worker_carrier_deliver(void *, const void *, void *, size_t *);
bool exact_worker_carrier_open_kept(void *, const uint8_t *, size_t, const uint8_t *, size_t);
const uint8_t *exact_worker_carrier_take_kept(void *, size_t *);
void exact_worker_carrier_release(void *);
uint64_t exact_worker_carrier_ticket(const void *);
const uint8_t *exact_worker_carrier_url(const void *, size_t *);
const uint8_t *exact_worker_carrier_method(const void *, size_t *);
const uint8_t *exact_worker_carrier_request_body(const void *, size_t *);
size_t exact_worker_carrier_header_count(const void *);
const uint8_t *exact_worker_carrier_header_name(const void *, size_t, size_t *);
const uint8_t *exact_worker_carrier_header_value(const void *, size_t, size_t *);
const uint8_t *exact_worker_carrier_request_debug(const void *, size_t *);
char *exact_mac_markdown(const char *, size_t, uint32_t, uint32_t, const char *, const char *);
void exact_mac_markdown_free(char *);
bool exact_worker_field_settled(void *, uint32_t, uint32_t);
int32_t exact_worker_image_sizes_try(void *, const ExactSceneNaturalImageSize *, size_t, const uint8_t *, size_t);
uint32_t exact_worker_webview_policy(void *, uint64_t, const ExactSceneTarget *);
int32_t exact_worker_webview_sizes(void *, uint64_t, const ExactSceneTarget *, uint32_t, float, float);
void exact_worker_app_modules_take(void *, void *, bool, void (*)(void *, uint64_t, uint64_t, uint64_t, uint64_t, bool, const uint8_t *, size_t, const uint8_t *, size_t), void (*)(void *, uint64_t));
bool exact_worker_app_modules_live(void *, uint64_t);
bool exact_worker_app_modules_publish(void *, uint64_t, const uint8_t *, size_t);
bool exact_worker_app_modules_reply(void *, uint64_t, bool, const uint8_t *, size_t);
void exact_worker_take_clipboard(void *, void *, void (*)(void *, const uint8_t *, size_t));
int32_t exact_worker_window_page(void *, bool, bool, uint16_t);
bool exact_worker_frame_resized(void *);
bool exact_worker_key_needs_wake(void *, uint64_t);
bool exact_worker_shortcut(void *, const ExactSceneTarget *, const ExactShownIdentity *, uint64_t);
void exact_worker_take_window_updates(void *, void *, void (*)(void *, uint32_t, uint32_t, bool, uint64_t, uint32_t));
