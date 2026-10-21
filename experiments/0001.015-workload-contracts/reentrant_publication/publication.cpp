// Native surrogate, not a Fire implementation.
// @ref LLP 0001.002#11-async-tasks-and-cancellation — active callbacks may finish after close.
// @ref LLP 0001.003#32-the-trace — ordered public observations, separate native evidence.
// @ref LLP 0001.004#5-foreign-functions-and-the-c-abi — synchronous value-returning reentry.
#include <curl/curl.h>
#include <array>
#include <chrono>
#include <cstring>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>
#include <unistd.h>

namespace {
void require(bool ok, const char *reason) {
    if (!ok) throw std::runtime_error(reason);
}
struct Application {
    int value = 7, revision = 41, generation = 101;
    bool open = true, published = false;
    int published_value = -1, published_revision = -1, published_generation = -1;
};
struct Token {
    int value, revision, generation, result;
};
struct Operation {
    Application app;
    Token token{7, 41, 101, 70};
    std::string schedule, mode;
    std::array<unsigned char, 8192> accepted{};
    std::array<unsigned char, CURL_MAX_WRITE_SIZE> paused{};
    size_t accepted_count = 0, paused_count = 0;
    std::vector<unsigned char> queued;
    bool in_foreign = false, did_pause = false, replayed = false;
    bool hook_called = false, prechecked = false, callback_accepted = false;
    bool overflow = false, replay_matches = true;
    std::vector<std::string> events;

    void event(const char *name, size_t n = 0, size_t returned = 0) {
        events.push_back("{\"event\":\"" + std::string(name) + "\",\"inside_foreign\":" +
            (in_foreign ? "true" : "false") + ",\"n\":" + std::to_string(n) +
            ",\"returned\":" + std::to_string(returned) +
            ",\"accepted\":" + std::to_string(accepted_count) +
            ",\"value\":" + std::to_string(app.value) +
            ",\"revision\":" + std::to_string(app.revision) +
            ",\"open\":" + (app.open ? "true" : "false") +
            ",\"generation\":" + std::to_string(app.generation) +
            ",\"published\":" + (app.published ? "true" : "false") +
            ",\"published_value\":" + std::to_string(app.published_value) +
            ",\"published_revision\":" + std::to_string(app.published_revision) +
            ",\"published_generation\":" + std::to_string(app.published_generation) + "}");
    }
    void edit(int value) {
        app.value = value;
        ++app.revision;
        event("edit");
    }
    void mutate() {
        if (schedule == "edit" || schedule == "edit_undo") edit(9);
        if (schedule == "edit_undo") edit(7);
        if (schedule == "close" || schedule == "close_reopen") {
            app.open = false;
            event("close");
        }
        if (schedule == "close_reopen") {
            // Revision is local to a registration. Reuse restores all other
            // checked fields, so only registration generation fences this ABA.
            app.open = true;
            ++app.generation;
            app.value = token.value;
            app.revision = token.revision;
            event("reopen_same_slot");
        }
    }
    size_t application_value(size_t n) {
        event("application_enter", n);
        mutate();
        const size_t decision = schedule == "callback_refuse" ? 0 : n;
        callback_accepted = decision == n;
        event("application_return", n, decision);
        return decision;
    }
    bool fresh() const {
        return app.open && app.revision == token.revision && app.generation == token.generation;
    }
    void publish() {
        event("publication_attempt");
        bool install = fresh() && callback_accepted;
        if (mode == "check_before_only") install = prechecked;
        if (mode == "value_only")
            install = app.open && app.generation == token.generation && app.value == token.value;
        if (mode == "missing_close")
            install = app.revision == token.revision && app.generation == token.generation;
        if (mode == "missing_generation")
            install = app.open && app.revision == token.revision;
        // Same thread, with no callback/foreign call/yield between validation
        // and installation. This is NOT safe against arbitrary concurrent writers.
        if (install) {
            app.published = true;
            app.published_value = token.result;
            app.published_revision = token.revision;
            app.published_generation = token.generation;
            event("published");
        } else event("refused");
    }
};

size_t receive(char *data, size_t size, size_t count, void *userdata) {
    auto &op = *static_cast<Operation *>(userdata);
    const size_t n = size * count;
    op.event("write_enter", n);
    if (!op.did_pause) {
        if (n > op.paused.size()) { op.overflow = true; return 0; }
        std::memcpy(op.paused.data(), data, n);
        op.paused_count = n;
        op.did_pause = true;
        op.event("write_pause_return", n, CURL_WRITEFUNC_PAUSE);
        return CURL_WRITEFUNC_PAUSE;
    }
    if (!op.replayed) {
        op.replay_matches = n >= op.paused_count &&
            std::memcmp(data, op.paused.data(), op.paused_count) == 0;
        op.replayed = true;
        op.event("paused_bytes_replayed", n);
    }
    size_t result = n;
    if (!op.hook_called) {
        op.hook_called = true;
        if (op.mode == "queue_value_callback") {
            // Deliberately illegal adapter: it guesses the host return value,
            // then runs the real value callback after the host call returns.
            op.queued.assign(data, data + n);
            op.event("queued_value_callback", n);
        } else result = op.application_value(n);
    }
    if (op.accepted_count + result > op.accepted.size()) {
        op.overflow = true;
        result = 0;
    }
    std::memcpy(op.accepted.data() + op.accepted_count, data, result);
    op.accepted_count += result;
    op.event("write_return", n, result);
    return result;
}

struct Handles {
    CURLM *multi = nullptr;
    CURL *easy = nullptr;
    bool attached = false;
    ~Handles() {
        if (attached) curl_multi_remove_handle(multi, easy);
        if (easy) curl_easy_cleanup(easy);
        if (multi) curl_multi_cleanup(multi);
    }
    void cleanup() {
        require(curl_multi_remove_handle(multi, easy) == CURLM_OK, "remove failed");
        attached = false;
        curl_easy_cleanup(easy);
        easy = nullptr;
        require(curl_multi_cleanup(multi) == CURLM_OK, "multi cleanup failed");
        multi = nullptr;
    }
};

void run(const std::string &url, const std::string &mode,
         const std::string &schedule, const std::string &output) {
    Operation op;
    op.mode = mode;
    op.schedule = schedule;
    op.event("expected_captured");
    // op owns all borrowed callback storage until the host handles are cleaned.
    Handles h;
    h.multi = curl_multi_init();
    h.easy = curl_easy_init();
    require(h.multi && h.easy, "initialization failed");
    require(curl_easy_setopt(h.easy, CURLOPT_URL, url.c_str()) == CURLE_OK, "CURLOPT_URL");
    require(curl_easy_setopt(h.easy, CURLOPT_PROTOCOLS_STR, "http") == CURLE_OK, "CURLOPT_PROTOCOLS_STR");
    require(curl_easy_setopt(h.easy, CURLOPT_PROXY, "") == CURLE_OK, "CURLOPT_PROXY");
    require(curl_easy_setopt(h.easy, CURLOPT_FOLLOWLOCATION, 0L) == CURLE_OK, "CURLOPT_FOLLOWLOCATION");
    require(curl_easy_setopt(h.easy, CURLOPT_HTTP_VERSION, CURL_HTTP_VERSION_1_1) == CURLE_OK, "CURLOPT_HTTP_VERSION");
    require(curl_easy_setopt(h.easy, CURLOPT_TIMEOUT_MS, 10000L) == CURLE_OK, "CURLOPT_TIMEOUT_MS");
    require(curl_easy_setopt(h.easy, CURLOPT_NOSIGNAL, 1L) == CURLE_OK, "CURLOPT_NOSIGNAL");
    require(curl_easy_setopt(h.easy, CURLOPT_WRITEFUNCTION, receive) == CURLE_OK, "CURLOPT_WRITEFUNCTION");
    require(curl_easy_setopt(h.easy, CURLOPT_WRITEDATA, &op) == CURLE_OK, "CURLOPT_WRITEDATA");
    require(curl_multi_add_handle(h.multi, h.easy) == CURLM_OK, "attach failed");
    h.attached = true;
    int running = 1, completion = -1, unpause_code = -1;
    bool resumed = false, done = false;
    const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(15);
    while (!done) {
        require(std::chrono::steady_clock::now() < deadline, "watchdog expired");
        require(curl_multi_perform(h.multi, &running) == CURLM_OK, "perform failed");
        if (op.did_pause && !resumed) {
            resumed = true;
            if (schedule == "stale_pending") {
                op.event("pending_completion_delayed");
                op.edit(9);
            }
            op.prechecked = op.fresh();
            op.event("precheck");
            op.in_foreign = true;
            op.event("foreign_enter");
            const auto code = curl_easy_pause(h.easy, CURLPAUSE_CONT);
            unpause_code = static_cast<int>(code);
            op.event("foreign_return", 0, code);
            op.in_foreign = false;
            require(code == CURLE_OK || (schedule == "callback_refuse" && code == CURLE_WRITE_ERROR),
                    "unpause failed");
            if (!op.queued.empty()) {
                op.application_value(op.queued.size());
                op.queued.clear();
            }
            op.publish();
        }
        int pending = 0;
        while (auto *message = curl_multi_info_read(h.multi, &pending)) {
            if (message->msg == CURLMSG_DONE) {
                done = true;
                completion = message->data.result;
                op.event("host_completion", 0, static_cast<size_t>(completion));
            }
        }
        if (!done) {
            int events = 0;
            require(curl_multi_poll(h.multi, nullptr, 0, 100, &events) == CURLM_OK, "poll failed");
        }
    }
    require(resumed, "no paused bytes");
    const auto calls_before_cleanup = op.events.size();
    h.cleanup();
    require(op.events.size() == calls_before_cleanup, "callback during cleanup");
    op.event("cleanup_backing_alive");
    std::ofstream bytes(output, std::ios::binary);
    bytes.write(reinterpret_cast<const char *>(op.accepted.data()),
                static_cast<std::streamsize>(op.accepted_count));
    bytes.close();
    require(bool(bytes), "accepted bytes output failed");
    op.event("public_final");
    // An error returned directly by unpause must survive a later successful
    // CURLMSG_DONE. In curl 8.5.0 this replay error is returned by easy.c
    // immediately, without being copied into the multi transfer's result.
    const int host_visible_error = unpause_code != CURLE_OK ? unpause_code : completion;
    std::cout << "{\"pid\":" << getpid() << ",\"libcurl\":\""
        << curl_version_info(CURLVERSION_NOW)->version << "\",\"mode\":\"" << mode
        << "\",\"schedule\":\"" << schedule << "\",\"accepted_bytes\":" << op.accepted_count
        << ",\"paused_bytes\":" << op.paused_count << ",\"unpause_code\":" << unpause_code
        << ",\"completion_code\":" << completion << ",\"host_visible_error\":" << host_visible_error
        << ",\"overflow\":" << (op.overflow ? "true" : "false")
        << ",\"replay_matches\":" << (op.replay_matches ? "true" : "false") << ",\"events\":[";
    for (size_t i = 0; i < op.events.size(); ++i) {
        if (i) std::cout << ',';
        std::cout << op.events[i];
    }
    std::cout << "]}\n";
}
}

int main(int argc, char **argv) {
    if (argc != 5) return 2;
    const std::string url = argv[1], mode = argv[2], schedule = argv[3];
    // Strict numeric loopback URL: argv cannot turn this probe into an internet client.
    const std::string prefix = "http://127.0.0.1:";
    if (url.rfind(prefix, 0) != 0) return 2;
    const auto slash = url.find('/', prefix.size());
    if (slash == std::string::npos || slash == prefix.size() || url.substr(slash) != "/fixture") return 2;
    for (size_t i = prefix.size(); i < slash; ++i) if (url[i] < '0' || url[i] > '9') return 2;
    if (mode != "candidate" && mode != "check_before_only" && mode != "value_only" &&
        mode != "missing_close" && mode != "missing_generation" && mode != "queue_value_callback") return 2;
    if (schedule != "unchanged" && schedule != "edit" && schedule != "edit_undo" &&
        schedule != "close" && schedule != "close_reopen" && schedule != "stale_pending" &&
        schedule != "callback_refuse") return 2;
    if (curl_global_init(CURL_GLOBAL_DEFAULT) != CURLE_OK) return 2;
    int status = 0;
    try { run(url, mode, schedule, argv[4]); }
    catch (const std::exception &error) { std::cerr << error.what() << '\n'; status = 1; }
    curl_global_cleanup();
    return status;
}
