#include <algorithm>
#include <cstdint>
#include <iostream>
#include <map>
#include <memory>
#include <stdexcept>
#include <string>
#include <utility>

// @ref LLP 0001.003#32-the-trace — native lifetime evidence is a separate relation.
struct Stats {
    int next = 0;
    std::map<std::string, int> live;
    std::map<std::string, long> bytes;
    void event(const std::string& name, const std::string& fields = "") {
        std::cout << "{\"event\":\"" << name << "\"" << fields << "}\n";
    }
    int allocate(const std::string& kind, long size) {
        int id = ++next;
        ++live[kind]; bytes[kind] += size;
        event("allocate", ",\"kind\":\"" + kind + "\",\"id\":" + std::to_string(id) +
              ",\"bytes\":" + std::to_string(size));
        return id;
    }
    void release(const std::string& kind, int id, long size) {
        --live[kind]; bytes[kind] -= size;
        event("free", ",\"kind\":\"" + kind + "\",\"id\":" + std::to_string(id) +
              ",\"bytes\":" + std::to_string(size));
    }
};
struct Native {
    Stats& stats;
    std::string kind;
    int id = 0;
    Native(Stats& s, std::string k): stats(s), kind(std::move(k)) {}
    ~Native() {
        stats.event("destructor", ",\"kind\":\"" + kind + "\",\"id\":" + std::to_string(id));
    }
};
template<class T, class... Args>
std::shared_ptr<T> tracked(Stats& s, Args&&... args) {
    T* p = new T(s, std::forward<Args>(args)...);
    p->id = s.allocate(p->kind, sizeof(T));
    auto kind = p->kind;
    int id = p->id;
    return std::shared_ptr<T>(p, [&s, kind, id](T* object) {
        delete object;
        s.release(kind, id, sizeof(T));
    });
}
struct Bytes {
    Stats& stats;
    std::string kind;
    std::unique_ptr<unsigned char[]> data;
    int id;
    long size;
    Bytes(Stats& s, std::string k, long n): stats(s), kind(std::move(k)),
        data(new unsigned char[n]), id(s.allocate(kind, n)), size(n) {
        std::fill_n(data.get(), size, static_cast<unsigned char>(7));
    }
    ~Bytes() {
        data.reset();
        stats.event("destructor", ",\"kind\":\"" + kind + "\",\"id\":" + std::to_string(id));
        stats.release(kind, id, size);
    }
};
struct Listener;
struct App: Native {
    Bytes payload;
    std::shared_ptr<Listener> listener;
    explicit App(Stats& s): Native(s, "app"), payload(s, "app_payload", 4096) {}
};
struct Capture: Native {
    Bytes payload;
    std::shared_ptr<App> app;
    Capture(Stats& s, std::shared_ptr<App> a): Native(s, "capture"),
        payload(s, "capture_payload", 1024), app(std::move(a)) {}
    void operator()(int generation) const {
        stats.event("notify", ",\"app_id\":" + std::to_string(app->id) +
                    ",\"generation\":" + std::to_string(generation));
    }
};
struct Listener: Native {
    std::shared_ptr<Capture> capture;
    explicit Listener(Stats& s): Native(s, "listener") {}
};
struct Backing: Native {
    Bytes payload;
    explicit Backing(Stats& s): Native(s, "backing"), payload(s, "backing_payload", 2048) {}
    long checksum() const {
        long sum = 0;
        for (long i = 0; i < payload.size; ++i) sum += payload.data[i];
        return sum;
    }
};
struct Slot {
    int generation = 0;
    bool open = false;
    std::shared_ptr<Listener> listener;
};
struct Token: Native {
    Slot* slot;
    int generation;
    Token(Stats& s, Slot& target): Native(s, "token"), slot(&target), generation(target.generation) {}
};
struct Operation: Native {
    std::shared_ptr<Backing> backing;
    std::shared_ptr<Token> token;
    std::shared_ptr<Listener> listener;
    bool retired = false;
    Operation(Stats& s, Slot& slot): Native(s, "operation"),
        backing(tracked<Backing>(s)), token(tracked<Token>(s, slot)), listener(slot.listener) {}
};
struct Fixture {
    Stats stats;
    Slot slot;
    std::string variant;
    std::weak_ptr<App> app_watch;
    std::weak_ptr<Listener> listener_watch;
    std::weak_ptr<Capture> capture_watch;
    std::weak_ptr<Backing> backing_watch;
    explicit Fixture(std::string v): variant(std::move(v)) {}
    std::shared_ptr<App> open() {
        ++slot.generation; slot.open = true;
        auto app = tracked<App>(stats);
        auto listener = tracked<Listener>(stats);
        listener->capture = tracked<Capture>(stats, app);
        app->listener = listener; slot.listener = listener;
        app_watch = app; listener_watch = listener; capture_watch = listener->capture;
        stats.event("open", ",\"generation\":" + std::to_string(slot.generation));
        return app;
    }
    std::shared_ptr<Operation> submit() {
        auto op = tracked<Operation>(stats, slot);
        backing_watch = op->backing;
        stats.event("submit", ",\"generation\":" + std::to_string(slot.generation));
        return op;
    }
    void update(const std::shared_ptr<App>& app) {
        std::weak_ptr<Capture> replaced = app->listener->capture;
        app->listener->capture = tracked<Capture>(stats, app);
        capture_watch = app->listener->capture;
        stats.event("update", std::string(",\"replaced_expired\":") + (replaced.expired() ? "true" : "false"));
    }
    // @ref LLP 0001.015#2-exercise-the-existing-access-and-retirement-rules — close detaches application reachability independently of host retirement.
    void close(const std::shared_ptr<Operation>& op) {
        slot.open = false;
        auto listener = slot.listener;
        slot.listener.reset();
        if (variant != "gated_retained") op->listener.reset();
        if (variant != "unbroken_cycle" && listener) listener->capture.reset();
        if (variant == "premature_backing") op->backing.reset();
        stats.event("close", ",\"generation\":" + std::to_string(slot.generation));
    }
    void logical_close(const std::shared_ptr<Operation>& op) {
        if (variant != "gated_retained") { close(op); return; }
        slot.open = false;
        // Break the app->listener cycle, but retain operation->listener->capture->app.
        if (slot.listener && slot.listener->capture) slot.listener->capture->app->listener.reset();
        slot.listener.reset();
        stats.event("close", ",\"generation\":" + std::to_string(slot.generation));
    }
    void read(const std::shared_ptr<Operation>& op) {
        stats.event("host_read", std::string(",\"readable\":") + (op->backing ? "true" : "false") +
                    ",\"checksum\":" + std::to_string(op->backing ? op->backing->checksum() : -1));
    }
    template<class Callback>
    void complete(const std::shared_ptr<Operation>& op, Callback callback) {
        read(op);
        auto token = op->token;
        bool same = token->generation == token->slot->generation;
        bool allowed = token->slot->open && (same || variant == "no_generation");
        stats.event("completion", ",\"generation\":" + std::to_string(token->generation) +
                    ",\"current_generation\":" + std::to_string(token->slot->generation) +
                    ",\"open\":" + (token->slot->open ? "true" : "false"));
        if (allowed && token->slot->listener && token->slot->listener->capture) {
            auto active = token->slot->listener->capture;
            stats.event("callback_enter", ",\"generation\":" + std::to_string(token->generation));
            callback();
            // Force the application capture to remain an actual stack owner through return.
            (*active)(token->generation);
            active.reset();
            stats.event("callback_return");
        } else stats.event("suppressed");
        token.reset();
        stats.event("retire");
        op->listener.reset(); op->backing.reset(); op->token.reset(); op->retired = true;
    }
    void checkpoint(const std::string& name, const std::shared_ptr<Operation>& op = {}) {
        auto reaches_app = [](const std::shared_ptr<Listener>& listener) {
            return listener && listener->capture && listener->capture->app;
        };
        bool op_path = op && reaches_app(op->listener);
        bool registry_lookup = op && op->token && reaches_app(op->token->slot->listener);
        bool app_listener = false, listener_capture = false, capture_app = false;
        if (auto a = app_watch.lock()) app_listener = static_cast<bool>(a->listener);
        if (auto l = listener_watch.lock()) listener_capture = static_cast<bool>(l->capture);
        if (auto c = capture_watch.lock()) capture_app = static_cast<bool>(c->app);
        std::string fields = ",\"name\":\"" + name + "\",\"app_expired\":" + (app_watch.expired() ? "true" : "false") +
            ",\"capture_expired\":" + (capture_watch.expired() ? "true" : "false") +
            ",\"listener_expired\":" + (listener_watch.expired() ? "true" : "false") +
            ",\"backing_expired\":" + (backing_watch.expired() ? "true" : "false") +
            ",\"operation_application_path\":" + (op_path ? "true" : "false") +
            ",\"token_registry_application_lookup\":" + (registry_lookup ? "true" : "false") +
            ",\"app_listener\":" + (app_listener ? "true" : "false") +
            ",\"listener_capture\":" + (listener_capture ? "true" : "false") +
            ",\"capture_app\":" + (capture_app ? "true" : "false") + ",\"live\":{";
        bool first = true;
        for (const auto& pair: stats.live) {
            if (!first) fields += ",";
            first = false; fields += "\"" + pair.first + "\":" + std::to_string(pair.second);
        }
        fields += "},\"bytes\":{"; first = true;
        for (const auto& pair: stats.bytes) {
            if (!first) fields += ",";
            first = false; fields += "\"" + pair.first + "\":" + std::to_string(pair.second);
        }
        stats.event("checkpoint", fields + "}");
    }
    void cleanup(const std::shared_ptr<Operation>& op) {
        stats.event("test_cleanup_begin");
        // Observations precede this test-only repair of deliberate leaks.
        if (auto a = app_watch.lock()) {
            if (a->listener) a->listener->capture.reset();
            a->listener.reset();
        }
        if (op) op->listener.reset();
        slot.listener.reset();
    }
};
void run_round(Fixture& f, const std::string& name, int round) {
    f.stats.event("round", ",\"index\":" + std::to_string(round));
    auto app = f.open();
    auto op = f.submit();
    for (int i = 0; i < 3; ++i) f.update(app);
    f.checkpoint("subscribed", op);
    if (name == "success") f.complete(op, [] {});
    if (name == "cancel_delayed" || name == "refusal") {
        f.stats.event(name == "refusal" ? "cancel_refused" : "cancel_requested");
        if (name == "refusal") f.stats.event("cleanup_refused");
    }
    if (name == "active_close") {
        f.complete(op, [&] {
            f.logical_close(op); app.reset(); f.stats.event("external_owner_dropped");
            f.checkpoint("inside_callback", op);
        });
        f.checkpoint("after_callback", op);
    } else {
        f.logical_close(op); app.reset(); f.stats.event("external_owner_dropped");
        f.checkpoint("after_close", op);
    }
    if (name == "stale_reuse") {
        auto newer = f.open();
        auto newer_op = f.submit();
        f.stats.event("slot_reused");
        f.complete(op, [] {});
        f.complete(newer_op, [] {});
        f.logical_close(newer_op); newer.reset();
        newer_op.reset();
        f.checkpoint("after_reused_close", op);
    } else if (!op->retired) {
        f.stats.event("pending_progress"); f.read(op);
        f.complete(op, [] {});
    }
    f.checkpoint("before_test_cleanup", op);
    f.cleanup(op); op.reset();
    f.checkpoint("drained");
}
int main(int argc, char** argv) {
    if (argc != 3) return 2;
    std::string variant = argv[1], name = argv[2];
    if (variant != "candidate" && variant != "gated_retained" && variant != "unbroken_cycle" &&
        variant != "premature_backing" && variant != "no_generation") return 2;
    if (name != "success" && name != "cancel_delayed" && name != "close_before_complete" &&
        name != "stale_reuse" && name != "active_close" && name != "refusal" && name != "repeated") return 2;
    Fixture fixture(variant);
    fixture.stats.event("begin", ",\"variant\":\"" + variant + "\",\"case\":\"" + name + "\"");
    for (int round = 0; round < (name == "repeated" ? 32 : 1); ++round) run_round(fixture, name, round);
    fixture.stats.event("end");
}
