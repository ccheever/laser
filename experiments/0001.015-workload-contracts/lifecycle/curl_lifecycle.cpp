// Native surrogate; no Fire compiler or checker executes here.
// @ref LLP 0001.002#88-resources — callback storage survives logical close.
// @ref LLP 0001.002#11-async-tasks-and-cancellation — closed owners suppress delivery.
#include <curl/curl.h>
#include <array>
#include <chrono>
#include <cstring>
#include <fstream>
#include <iostream>
#include <memory>
#include <stdexcept>
#include <string>
#include <unistd.h>

namespace {
constexpr size_t capacity = 131072;
struct Counters {
    size_t foreign_calls = 0, application_calls = 0, accepted = 0;
    size_t pauses = 0, paused_bytes = 0, redeliveries = 0;
    size_t synchronous_unpause_calls = 0, suppressed_closed_calls = 0;
    size_t callbacks_after_cleanup = 0, max_offered_bytes = 0;
    bool redelivery_matches = true, overflow = false, closed = false;
};
struct Operation {
    std::array<unsigned char, capacity> accepted{};
    std::array<unsigned char, CURL_MAX_WRITE_SIZE> paused_copy{};
    Counters count;
    bool broken_accept_pause = false, close_during_unpause = false;
    bool in_unpause = false, waiting_redelivery = false;
};
void require(bool ok, const char *message) {
    if (!ok) throw std::runtime_error(message);
}
size_t receive(char *ptr, size_t size, size_t nmemb, void *userdata) {
    auto &op = *static_cast<Operation *>(userdata);
    auto &c = op.count;
    const size_t n = size * nmemb;
    ++c.foreign_calls;
    if (op.in_unpause) ++c.synchronous_unpause_calls;
    if (n > c.max_offered_bytes) c.max_offered_bytes = n;
    if (c.closed) {
        ++c.suppressed_closed_calls;
        return 0;
    }
    if (n == 0) return 0;
    if (c.pauses == 0) {
        if (n > op.paused_copy.size()) { c.overflow = true; return 0; }
        std::memcpy(op.paused_copy.data(), ptr, n);
        c.paused_bytes = n;
        ++c.pauses;
        op.waiting_redelivery = true;
        if (op.broken_accept_pause) {
            // Safe negative control: acceptance before PAUSE duplicates the redelivery.
            std::memcpy(op.accepted.data(), ptr, n);
            c.accepted = n;
            ++c.application_calls;
        }
        return CURL_WRITEFUNC_PAUSE;
    }
    if (op.waiting_redelivery) {
        ++c.redeliveries;
        c.redelivery_matches = n >= c.paused_bytes &&
            std::memcmp(ptr, op.paused_copy.data(), c.paused_bytes) == 0;
        op.waiting_redelivery = false;
    }
    if (c.accepted + n > op.accepted.size()) { c.overflow = true; return 0; }
    ++c.application_calls;
    std::memcpy(op.accepted.data() + c.accepted, ptr, n);
    c.accepted += n;
    if (op.close_during_unpause) {
        // The invocation already on the stack may finish, but no new one may begin.
        c.closed = true;
        return 0;
    }
    return n;
}
struct Handles {
    CURLM *multi = nullptr;
    CURL *easy = nullptr;
    bool attached = false;
    void cleanup() {
        if (attached) {
            require(curl_multi_remove_handle(multi, easy) == CURLM_OK, "remove failed");
            attached = false;
        }
        if (easy) { curl_easy_cleanup(easy); easy = nullptr; }
        if (multi) { require(curl_multi_cleanup(multi) == CURLM_OK, "multi cleanup failed"); multi = nullptr; }
    }
    ~Handles() {
        if (attached) curl_multi_remove_handle(multi, easy);
        if (easy) curl_easy_cleanup(easy);
        if (multi) curl_multi_cleanup(multi);
    }
};
struct Observation {
    Counters count;
    int completion_code = -1;
    bool completion_seen = false, detached = false;
    size_t retained_before_close = 0, retained_after_close = 0;
    size_t retained_until_cleanup = 0, retained_after_cleanup = 0;
    double elapsed_ms = 0;
};
Observation run(const std::string &url, const std::string &mode, const std::string &output) {
    const auto start = std::chrono::steady_clock::now();
    auto op = std::make_unique<Operation>();
    op->broken_accept_pause = mode == "broken_accept_pause";
    op->close_during_unpause = mode == "close_during_unpause";
    Handles h;
    h.multi = curl_multi_init();
    h.easy = curl_easy_init();
    require(h.multi && h.easy, "curl init failed");
    require(curl_easy_setopt(h.easy, CURLOPT_URL, url.c_str()) == CURLE_OK, "URL failed");
    require(curl_easy_setopt(h.easy, CURLOPT_PROTOCOLS_STR, "http") == CURLE_OK, "protocol failed");
    require(curl_easy_setopt(h.easy, CURLOPT_PROXY, "") == CURLE_OK, "proxy disable failed");
    require(curl_easy_setopt(h.easy, CURLOPT_HTTP_VERSION, CURL_HTTP_VERSION_1_1) == CURLE_OK, "HTTP version failed");
    require(curl_easy_setopt(h.easy, CURLOPT_FOLLOWLOCATION, 0L) == CURLE_OK, "redirect disable failed");
    require(curl_easy_setopt(h.easy, CURLOPT_TIMEOUT_MS, 10000L) == CURLE_OK, "timeout failed");
    require(curl_easy_setopt(h.easy, CURLOPT_NOSIGNAL, 1L) == CURLE_OK, "nosignal failed");
    require(curl_easy_setopt(h.easy, CURLOPT_WRITEFUNCTION, receive) == CURLE_OK, "write function failed");
    require(curl_easy_setopt(h.easy, CURLOPT_WRITEDATA, op.get()) == CURLE_OK, "write data failed");
    require(curl_multi_add_handle(h.multi, h.easy) == CURLM_OK, "add failed");
    h.attached = true;
    Observation result;
    result.retained_before_close = sizeof(Operation);
    bool resumed = false, cancel = false;
    int running = 1;
    const auto deadline = start + std::chrono::seconds(15);
    while (true) {
        require(std::chrono::steady_clock::now() < deadline, "watchdog expired");
        require(curl_multi_perform(h.multi, &running) == CURLM_OK, "perform failed");
        if (op->count.pauses && !resumed) {
            resumed = true;
            if (mode == "cancel_paused") {
                op->count.closed = true;
                result.retained_after_close = sizeof(Operation);
                cancel = true;
                break;
            }
            if (mode == "closed_unpause") {
                op->count.closed = true;
                result.retained_after_close = sizeof(Operation);
            }
            op->in_unpause = true;
            const auto code = curl_easy_pause(h.easy, CURLPAUSE_CONT);
            op->in_unpause = false;
            // A closed write callback intentionally aborts; libcurl may report it here.
            require(code == CURLE_OK || (op->count.closed && code == CURLE_WRITE_ERROR), "unpause failed");
        }
        int pending = 0;
        while (auto *msg = curl_multi_info_read(h.multi, &pending)) {
            if (msg->msg == CURLMSG_DONE) {
                result.completion_seen = true;
                result.completion_code = msg->data.result;
            }
        }
        if (result.completion_seen) break;
        if (!running) {
            // unpause can complete synchronously; inspect the message queue on the next pass.
            require(resumed, "transfer stopped without completion");
        }
        int events = 0;
        require(curl_multi_poll(h.multi, nullptr, 0, 100, &events) == CURLM_OK, "poll failed");
    }
    if (!op->count.closed) op->count.closed = true;
    result.retained_after_close = sizeof(Operation);
    const auto callbacks_before_detach = op->count.foreign_calls;
    require(curl_multi_remove_handle(h.multi, h.easy) == CURLM_OK, "detach failed");
    h.attached = false;
    result.detached = true;
    // Drive the now-empty multi handle while userdata remains alive.
    for (int i = 0; i < 3; ++i)
        require(curl_multi_perform(h.multi, &running) == CURLM_OK, "post-detach perform failed");
    result.retained_until_cleanup = sizeof(Operation);
    h.cleanup();
    op->count.callbacks_after_cleanup = op->count.foreign_calls - callbacks_before_detach;
    result.count = op->count;
    std::ofstream bytes(output, std::ios::binary);
    bytes.write(reinterpret_cast<const char *>(op->accepted.data()), static_cast<std::streamsize>(op->count.accepted));
    bytes.close();
    require(bool(bytes), "output write failed");
    op.reset();
    result.retained_after_cleanup = 0;
    require(cancel || result.completion_seen, "missing completion");
    result.elapsed_ms = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - start).count();
    return result;
}
}
int main(int argc, char **argv) {
    if (argc != 4) { std::cerr << "usage: curl_lifecycle URL MODE ACCEPTED_FILE\n"; return 2; }
    const std::string url = argv[1], mode = argv[2];
    // Do not allow this harness to become an internet client through an argument.
    if (url.rfind("http://127.0.0.1:", 0) != 0 || url.find('@') != std::string::npos) return 2;
    if (mode != "resume" && mode != "cancel_paused" && mode != "closed_unpause" &&
        mode != "close_during_unpause" && mode != "broken_accept_pause") return 2;
    if (curl_global_init(CURL_GLOBAL_DEFAULT) != CURLE_OK) return 2;
    int status = 0;
    try {
        const auto r = run(url, mode, argv[3]);
        const auto &c = r.count;
        std::cout << "{\"pid\":" << getpid() << ",\"libcurl\":\"" << curl_version_info(CURLVERSION_NOW)->version
            << "\",\"mode\":\"" << mode << "\",\"foreign_calls\":" << c.foreign_calls
            << ",\"application_calls\":" << c.application_calls << ",\"accepted_bytes\":" << c.accepted
            << ",\"pauses\":" << c.pauses << ",\"paused_bytes\":" << c.paused_bytes
            << ",\"redeliveries\":" << c.redeliveries << ",\"redelivery_matches\":" << (c.redelivery_matches ? "true" : "false")
            << ",\"synchronous_unpause_calls\":" << c.synchronous_unpause_calls
            << ",\"suppressed_closed_calls\":" << c.suppressed_closed_calls
            << ",\"callbacks_after_detach_through_cleanup\":" << c.callbacks_after_cleanup
            << ",\"max_offered_bytes\":" << c.max_offered_bytes << ",\"overflow\":" << (c.overflow ? "true" : "false")
            << ",\"completion_seen\":" << (r.completion_seen ? "true" : "false")
            << ",\"completion_code\":" << r.completion_code << ",\"detached\":" << (r.detached ? "true" : "false")
            << ",\"retained_before_close\":" << r.retained_before_close
            << ",\"retained_after_close\":" << r.retained_after_close
            << ",\"retained_until_cleanup\":" << r.retained_until_cleanup
            << ",\"retained_after_cleanup\":" << r.retained_after_cleanup
            << ",\"retained_accounting\":\"sizeof Operation including fixed payload/callback backing; excludes curl/allocator internals\""
            << ",\"elapsed_ms\":" << r.elapsed_ms << "}\n";
    } catch (const std::exception &e) { std::cerr << e.what() << '\n'; status = 1; }
    curl_global_cleanup();
    return status;
}
