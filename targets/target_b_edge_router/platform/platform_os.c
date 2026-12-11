/*
 * Gate 3.3 (`LLP 0016 §1.3 & §2`): `--platform=os` Multi-Worker `epoll` Production Runtime for
 * Target B (`a2-edge-router`) — pure Laser + narrow C11 platform + `libibex_embed_c.a`!
 *
 * Architecture (`LLP 0016` Pass 2 convergence):
 * - N = 8 shared-nothing worker threads (default; `--workers N`), each creating its own
 *   thread-affine `IbexEmbedVm` on that OS thread from one immutable `Sync` `IbexEmbedTemplate`!
 * - 1 lightweight accept loop distributing accepted TCP sockets strictly round-robin across
 *   workers via non-blocking pipe (exact 1-connection-per-worker balance on Gate 3.3's 8-conn
 *   Keep-Alive bakeoff — zero `SO_REUSEPORT` balls-into-bins skew!).
 * - Opportunistic non-blocking `read`/`write` before arming `epoll` (avoiding redundant syscalls
 *   on saturated Keep-Alive loops).
 * - Domain-agnostic 64B cache-line-padded `SharedI64` atomic slots + cross-worker shutdown
 *   wakeup pipe (`platform_wake_all_workers`) driving the EXACT SAME verified Beam
 *   `conn_machine` + `http1_parse` + `hmac_sha256` + `webhook_json`!
 *
 * @ref LLP 0016#gate-33----platformos-multi-worker-reactor-concurrency-verification--same-host-bakeoff-passed-2026-12-11 — OS runtime
 */

#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/socket.h>
#include <unistd.h>

#include "platform.h"
#include "app_ibc.h"

#define OS_MAX_WORKERS 16u
#define OS_CONNS_PER_WORKER 16u
#define OS_EPOLL_EVENTS 64

typedef struct {
    _Alignas(64) _Atomic uint64_t val;
    uint8_t _pad[56];
} PaddedSlot;

typedef struct {
    PaddedSlot               slots[TB_MAX_SLOTS];
    _Atomic uint32_t         shutdown_flag;
    uint32_t                 num_workers;
    int                      wake_pipes[OS_MAX_WORKERS][2];
    int                      listen_fd;
    const IbexEmbedTemplate *tmpl;
    const uint8_t           *secret_ptr;
    uint32_t                 secret_len;
} OsPlatform;

static uint64_t os_i64_load(void *vp, uint32_t slot) {
    OsPlatform *os = (OsPlatform *)vp;
    return atomic_load_explicit(&os->slots[slot & 7u].val, memory_order_relaxed);
}

static bool os_i64_cas(void *vp, uint32_t slot, uint64_t expected, uint64_t desired) {
    OsPlatform *os = (OsPlatform *)vp;
    uint64_t exp = expected;
    return atomic_compare_exchange_weak_explicit(
        &os->slots[slot & 7u].val, &exp, desired, memory_order_relaxed, memory_order_relaxed);
}

static void os_request_shutdown(void *vp) {
    OsPlatform *os = (OsPlatform *)vp;
    if (atomic_exchange_explicit(&os->shutdown_flag, 1u, memory_order_acq_rel) == 0u) {
        /* Wake accept thread (shut down listening socket) AND all worker epoll_wait loops! */
        if (os->listen_fd >= 0) {
            shutdown(os->listen_fd, SHUT_RDWR);
        }
        int32_t sentinel = -1;
        for (uint32_t i = 0u; i < os->num_workers; i++) {
            ssize_t r = write(os->wake_pipes[i][1], &sentinel, sizeof(sentinel));
            (void)r;
        }
    }
}

static const RouterPlatformOps OS_OPS = {
    .shared_i64_load = os_i64_load,
    .shared_i64_cas = os_i64_cas,
    .request_shutdown = os_request_shutdown,
    .on_event = NULL,
    .buggify = NULL,
    .assert_sometimes = NULL,
};

static int set_nonblock(int fd) {
    int flags = fcntl(fd, F_GETFL, 0);
    if (flags < 0) return -1;
    return fcntl(fd, F_SETFL, flags | O_NONBLOCK);
}

typedef struct {
    OsPlatform *os;
    uint32_t    worker_id;
    pthread_mutex_t *ready_mu;
    pthread_cond_t  *ready_cv;
    uint32_t        *ready_cnt;
} OsWorkerArg;

static void close_slot(int epfd, RouterConnSlot *slot, uint32_t *live_conns) {
    if (slot->fd >= 0) {
        epoll_ctl(epfd, EPOLL_CTL_DEL, slot->fd, NULL);
        close(slot->fd);
        slot->fd = -1;
        if (*live_conns > 0u) *live_conns -= 1u;
    }
}

static void pump_slot_io(int epfd, RouterWorker *rw, RouterConnSlot *slot, uint32_t *live_conns) {
    /* Opportunistic non-blocking read -> Beam ConnMachine -> opportunistic write loop! */
    for (;;) {
        if (slot->state.phase == 0u || slot->state.phase == 1u) {
            /* If unread bytes already buffered (Keep-Alive pipelining), step immediately! */
            if (slot->rx_filled > slot->rx_pos) {
                uint32_t act = router_worker_drive_rx(rw, slot);
                if (act == 1u) continue; /* ready to write! */
                if (act == 4u) { close_slot(epfd, slot, live_conns); return; }
            }
            /* Read more bytes from non-blocking socket */
            if (slot->rx_pos > 0u) {
                uint32_t rem = slot->rx_filled - slot->rx_pos;
                if (rem > 0u) memmove(slot->rx_buf, slot->rx_buf + slot->rx_pos, rem);
                slot->rx_filled = rem;
                slot->rx_pos = 0u;
            }
            if (slot->rx_filled >= TB_RX_CAP) {
                close_slot(epfd, slot, live_conns);
                return;
            }
            ssize_t n = recv(slot->fd, slot->rx_buf + slot->rx_filled, TB_RX_CAP - slot->rx_filled, 0);
            if (n > 0) {
                slot->rx_filled += (uint32_t)n;
                uint32_t act = router_worker_drive_rx(rw, slot);
                if (act == 4u) { close_slot(epfd, slot, live_conns); return; }
                if (act == 1u) continue; /* immediately attempt write! */
                /* ACT_WAIT_READ: wait for next epoll EPOLLIN */
                return;
            }
            if (n == 0) {
                close_slot(epfd, slot, live_conns);
                return;
            }
            if (errno == EINTR) continue;
            if (errno == EAGAIN || errno == EWOULDBLOCK) return;
            close_slot(epfd, slot, live_conns);
            return;
        } else if (slot->state.phase == 2u) {
            uint32_t rem = slot->state.tx_len - slot->state.tx_sent;
            if (rem == 0u) {
                StepAction ta = {0};
                (void)laser_step_conn_tx_done(&slot->state, 0u, &ta);
                slot->state = ta.conn;
                if (ta.action == 4u) { close_slot(epfd, slot, live_conns); return; }
                continue;
            }
            ssize_t w = send(slot->fd, slot->tx_buf + slot->state.tx_sent, rem, MSG_NOSIGNAL);
            if (w > 0) {
                StepAction ta = {0};
                (void)laser_step_conn_tx_done(&slot->state, (uint32_t)w, &ta);
                slot->state = ta.conn;
                if (ta.action == 4u) {
                    close_slot(epfd, slot, live_conns);
                    return;
                }
                if (ta.action == 0u) {
                    /* Keep-Alive complete: only re-enter if pipelined bytes are already buffered,
                       otherwise return to level-triggered epoll_wait (saving 1 EAGAIN recv/req!). */
                    if (slot->rx_filled > slot->rx_pos) continue;
                    return;
                }
                /* Partial write: arm EPOLLOUT */
                struct epoll_event ev;
                ev.events = EPOLLIN | EPOLLOUT;
                ev.data.ptr = slot;
                epoll_ctl(epfd, EPOLL_CTL_MOD, slot->fd, &ev);
                return;
            }
            if (w < 0 && errno == EINTR) continue;
            if (w < 0 && (errno == EAGAIN || errno == EWOULDBLOCK)) {
                struct epoll_event ev;
                ev.events = EPOLLIN | EPOLLOUT;
                ev.data.ptr = slot;
                epoll_ctl(epfd, EPOLL_CTL_MOD, slot->fd, &ev);
                return;
            }
            close_slot(epfd, slot, live_conns);
            return;
        } else {
            close_slot(epfd, slot, live_conns);
            return;
        }
    }
}

static void *os_worker_main(void *vp) {
    OsWorkerArg *arg = (OsWorkerArg *)vp;
    OsPlatform *os = arg->os;
    uint32_t wid = arg->worker_id;

    /* Create thread-affine `IbexEmbedVm` on THIS OS thread (`LLP 0016 §1.1`)! */
    RouterWorker rw;
    memset(&rw, 0, sizeof(rw));
    rw.worker_id = wid;
    rw.tmpl = os->tmpl;
    rw.vm_seed = 0u;
    rw.secret_ptr = os->secret_ptr;
    rw.secret_len = os->secret_len;
    rw.ops = &OS_OPS;
    rw.pctx = os;
    if (ibex_embed_vm_new(os->tmpl, 1024u * 1024u, TB_POLICY_FUEL, 0u, NULL, NULL, &rw.vm) != IBEX_CALL_OK) {
        fprintf(stderr, "worker %u failed to create ibex VM\n", wid);
        exit(10);
    }
    (void)ibex_embed_vm_resolve_global(rw.vm, (const uint8_t *)"evalPolicy", 10u, &rw.eval_policy_slot);
    (void)ibex_embed_vm_resolve_global(rw.vm, (const uint8_t *)"faultSpin", 9u, &rw.fault_spin_slot);

    int epfd = epoll_create1(EPOLL_CLOEXEC);
    if (epfd < 0) { perror("epoll_create1"); exit(11); }

    int pipe_rd = os->wake_pipes[wid][0];
    set_nonblock(pipe_rd);
    struct epoll_event pev;
    pev.events = EPOLLIN;
    pev.data.ptr = NULL; /* sentinel for pipe_rd! */
    epoll_ctl(epfd, EPOLL_CTL_ADD, pipe_rd, &pev);

    /* Fixed uniform-ownership connection table owned strictly by this worker! */
    RouterConnSlot *slots = (RouterConnSlot *)calloc(OS_CONNS_PER_WORKER, sizeof(RouterConnSlot));
    for (uint32_t i = 0u; i < OS_CONNS_PER_WORKER; i++) slots[i].fd = -1;
    uint32_t live_conns = 0u;

    /* Signal main that this worker's VM + epoll reactor is warm and ready! */
    pthread_mutex_lock(arg->ready_mu);
    *arg->ready_cnt += 1u;
    pthread_cond_broadcast(arg->ready_cv);
    pthread_mutex_unlock(arg->ready_mu);

    struct epoll_event events[OS_EPOLL_EVENTS];
    for (;;) {
        int shutting_down = atomic_load_explicit(&os->shutdown_flag, memory_order_acquire) != 0u;
        if (shutting_down && live_conns == 0u) break;
        int n = epoll_wait(epfd, events, OS_EPOLL_EVENTS, shutting_down ? 25 : -1);
        if (n < 0) {
            if (errno == EINTR) continue;
            break;
        }
        for (int i = 0; i < n; i++) {
            if (events[i].data.ptr == NULL) {
                /* Drain accepted FDs (or `-1` shutdown sentinel) from round-robin acceptor pipe */
                for (;;) {
                    int32_t cfd = -2;
                    ssize_t r = read(pipe_rd, &cfd, sizeof(cfd));
                    if (r != (ssize_t)sizeof(cfd)) break;
                    if (cfd < 0) {
                        /* Shutdown wakeup sentinel! */
                        break;
                    }
                    RouterConnSlot *free_s = NULL;
                    for (uint32_t k = 0u; k < OS_CONNS_PER_WORKER; k++) {
                        if (slots[k].fd < 0) { free_s = &slots[k]; break; }
                    }
                    if (!free_s) {
                        close(cfd);
                        continue;
                    }
                    set_nonblock(cfd);
                    int one = 1;
                    setsockopt(cfd, IPPROTO_TCP, TCP_NODELAY, &one, sizeof(one));
                    free_s->fd = cfd;
                    free_s->rx_filled = 0u;
                    free_s->rx_pos = 0u;
                    (void)laser_conn_init(&free_s->state);
                    live_conns += 1u;

                    struct epoll_event cev;
                    cev.events = EPOLLIN;
                    cev.data.ptr = free_s;
                    epoll_ctl(epfd, EPOLL_CTL_ADD, cfd, &cev);
                    pump_slot_io(epfd, &rw, free_s, &live_conns);
                }
            } else {
                RouterConnSlot *slot = (RouterConnSlot *)events[i].data.ptr;
                if (slot->fd >= 0) {
                    if (events[i].events & (EPOLLERR | EPOLLHUP)) {
                        /* Drain any buffered data or close cleanly */
                        pump_slot_io(epfd, &rw, slot, &live_conns);
                        if (slot->fd >= 0 && slot->state.phase != 2u) {
                            close_slot(epfd, slot, &live_conns);
                        }
                    } else {
                        pump_slot_io(epfd, &rw, slot, &live_conns);
                    }
                }
            }
        }
    }

    /* Strict reverse-dependency teardown: close all sockets -> free slots -> close epfd -> free VM! */
    for (uint32_t i = 0u; i < OS_CONNS_PER_WORKER; i++) {
        if (slots[i].fd >= 0) close_slot(epfd, &slots[i], &live_conns);
    }
    free(slots);
    close(epfd);
    ibex_embed_vm_free(rw.vm);
    return NULL;
}

int main(int argc, char **argv) {
    signal(SIGPIPE, SIG_IGN);
    uint16_t port = 0u;
    const char *secret = "";
    uint32_t num_workers = 8u;
    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "--port") == 0 && i + 1 < argc) {
            port = (uint16_t)atoi(argv[++i]);
        } else if (strcmp(argv[i], "--secret") == 0 && i + 1 < argc) {
            secret = argv[++i];
        } else if (strcmp(argv[i], "--workers") == 0 && i + 1 < argc) {
            int nw = atoi(argv[++i]);
            if (nw >= 1 && nw <= (int)OS_MAX_WORKERS) num_workers = (uint32_t)nw;
        } else if (strcmp(argv[i], "--mode") == 0 && i + 1 < argc) {
            ++i; /* accept `--mode interp` for CLI parity with Hybrid */
        }
    }

    /* Use precompiled `.ibc` bytes directly (zero runtime TS compiler overhead / zero oxc!) */
    IbexEmbedTemplate *tmpl = NULL;
    if (ibex_embed_template_new(TB_PRECOMPILED_IBC, sizeof(TB_PRECOMPILED_IBC), NULL, &tmpl) != IBEX_CALL_OK) {
        fprintf(stderr, "failed to create RealmTemplate\n");
        return 3;
    }

    OsPlatform os;
    memset(&os, 0, sizeof(os));
    os.num_workers = num_workers;
    os.tmpl = tmpl;
    os.secret_ptr = (const uint8_t *)secret;
    os.secret_len = (uint32_t)strlen(secret);
    os.listen_fd = -1;
    for (uint32_t i = 0u; i < TB_MAX_SLOTS; i++) atomic_init(&os.slots[i].val, 0u);
    atomic_init(&os.shutdown_flag, 0u);

    for (uint32_t i = 0u; i < num_workers; i++) {
        if (pipe(os.wake_pipes[i]) != 0) { perror("pipe"); return 4; }
    }

    pthread_mutex_t ready_mu = PTHREAD_MUTEX_INITIALIZER;
    pthread_cond_t ready_cv = PTHREAD_COND_INITIALIZER;
    uint32_t ready_cnt = 0u;

    pthread_t ths[OS_MAX_WORKERS];
    OsWorkerArg wargs[OS_MAX_WORKERS];
    for (uint32_t i = 0u; i < num_workers; i++) {
        wargs[i] = (OsWorkerArg){ &os, i, &ready_mu, &ready_cv, &ready_cnt };
        if (pthread_create(&ths[i], NULL, os_worker_main, &wargs[i]) != 0) {
            perror("pthread_create");
            return 5;
        }
    }

    /* Wait until all N worker VMs are warm before binding/printing READY */
    pthread_mutex_lock(&ready_mu);
    while (ready_cnt < num_workers) pthread_cond_wait(&ready_cv, &ready_mu);
    pthread_mutex_unlock(&ready_mu);

    int lfd = socket(AF_INET, SOCK_STREAM, 0);
    if (lfd < 0) { perror("socket"); return 6; }
    int one = 1;
    setsockopt(lfd, SOL_SOCKET, SO_REUSEADDR, &one, sizeof(one));
    struct sockaddr_in sa;
    memset(&sa, 0, sizeof(sa));
    sa.sin_family = AF_INET;
    sa.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    sa.sin_port = htons(port);
    if (bind(lfd, (struct sockaddr *)&sa, sizeof(sa)) != 0) { perror("bind"); return 7; }
    if (listen(lfd, 256) != 0) { perror("listen"); return 8; }
    socklen_t salen = sizeof(sa);
    getsockname(lfd, (struct sockaddr *)&sa, &salen);
    uint16_t actual_port = ntohs(sa.sin_port);
    os.listen_fd = lfd;

    printf("READY %u\n", (unsigned)actual_port);
    fflush(stdout);

    /* Round-robin acceptor loop handing accepted FDs deterministically across N workers! */
    uint32_t rr = 0u;
    while (atomic_load_explicit(&os.shutdown_flag, memory_order_acquire) == 0u) {
        int cfd = accept(lfd, NULL, NULL);
        if (cfd < 0) {
            if (errno == EINTR) continue;
            break;
        }
        if (atomic_load_explicit(&os.shutdown_flag, memory_order_acquire) != 0u) {
            close(cfd);
            break;
        }
        int32_t fd_msg = (int32_t)cfd;
        uint32_t target = rr % num_workers;
        rr += 1u;
        if (write(os.wake_pipes[target][1], &fd_msg, sizeof(fd_msg)) != (ssize_t)sizeof(fd_msg)) {
            close(cfd);
        }
    }

    close(lfd);
    for (uint32_t i = 0u; i < num_workers; i++) {
        pthread_join(ths[i], NULL);
        close(os.wake_pipes[i][0]);
        close(os.wake_pipes[i][1]);
    }
    /* Free shared immutable template strictly AFTER all worker threads joined & freed VMs! */
    ibex_embed_template_free(tmpl);
    return 0;
}
