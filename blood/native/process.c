// Callers own deadlines, output budgets, job scheduling and cancellation.
// Each handle pins one session leader until its final descendant observation.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <pthread.h>
#include <poll.h>
#include <sys/ioctl.h>
#include <signal.h>
#include <spawn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
#ifdef __APPLE__
#include <sys/sysctl.h>
#else
#include <dirent.h>
#include <sched.h>
#include <sys/syscall.h>
#endif

extern char **environ;

typedef struct {
    pid_t pid, parent, group, session;
    uint64_t birth;
    int owned, zombie;
} Process;

typedef struct {
    Process *rows;
    size_t count, capacity;
} Table;

typedef struct Job {
    uint64_t handle;
    pid_t leader;
    int fd[3], busy, sampled_exit;
    int64_t next_sample;
    Table known;
    struct Job *next;
} Job;

// Reject stale handles and concurrent access to the same job. Never hold the
// registry mutex across spawn, I/O, process observation or cleanup.
static pthread_mutex_t registry = PTHREAD_MUTEX_INITIALIZER;
static Job *jobs;
static uint64_t serial = 1;

static Job *acquire(uint64_t handle) {
    pthread_mutex_lock(&registry);
    Job *job = jobs;
    while (job && job->handle != handle) job = job->next;
    if (job && job->busy) job = NULL;
    if (job) job->busy = 1;
    pthread_mutex_unlock(&registry);
    return job;
}

static void release(Job *job) {
    pthread_mutex_lock(&registry);
    job->busy = 0;
    pthread_mutex_unlock(&registry);
}

void ccn_proc_pause(void) {
    nanosleep(&(struct timespec){.tv_nsec = 5000000}, NULL);
}

int64_t ccn_proc_cpus(void) {
    long cpus = sysconf(_SC_NPROCESSORS_ONLN);
#ifdef __linux__
    cpu_set_t set;
    if (!sched_getaffinity(0, sizeof(set), &set)) cpus = CPU_COUNT(&set);
    FILE *cpu = fopen("/sys/fs/cgroup/cpu.max", "re");
    if (cpu) {
        long quota, period;
        if (fscanf(cpu, "%ld %ld", &quota, &period) == 2 && quota > 0 && period > 0 &&
            quota / period < cpus) cpus = quota / period;
        fclose(cpu);
    }
#endif
    return cpus > 0 ? cpus : 1;
}

static void drop_fd(int *fd) {
    if (*fd >= 0) close(*fd);
    *fd = -1;
}

static int configure_fd(int *fd, int nonblock) {
    if (*fd < 0) return errno;
    if (*fd <= STDERR_FILENO) {
        int copy = fcntl(*fd, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
        if (copy < 0) return errno;
        close(*fd);
        *fd = copy;
    }
    if (fcntl(*fd, F_SETFD, FD_CLOEXEC) < 0) return errno;
    if (nonblock && fcntl(*fd, F_SETFL, O_NONBLOCK) < 0) return errno;
    return 0;
}

static int channels(Job *job, int child[3], int protocol) {
    for (int i = 0; i < 3; i++) {
        if (!i && !protocol) {
            child[i] = open("/dev/null", O_RDONLY | O_CLOEXEC);
        } else {
            int pair[2];
#ifdef __APPLE__
            if (pipe(pair)) return errno;
#else
            if (pipe2(pair, O_CLOEXEC)) return errno;
#endif
            job->fd[i] = pair[i == 0];
            child[i] = pair[i != 0];
            int error = configure_fd(&job->fd[i], 1);
            if (error) return error;
#ifdef __APPLE__
            if (!i && fcntl(job->fd[i], F_SETNOSIGPIPE, 1) < 0) return errno;
#endif
        }
        int error = configure_fd(&child[i], 0);
        if (error) return error;
    }
    return 0;
}

static int launch(Job *job, char **args, const char *cwd, int child[3], char **env) {
    posix_spawnattr_t attr;
    int error = posix_spawnattr_init(&attr);
    if (error) return error;
    posix_spawn_file_actions_t actions;
    error = posix_spawn_file_actions_init(&actions);
    if (error) {
        posix_spawnattr_destroy(&attr);
        return error;
    }
    short flags = POSIX_SPAWN_SETSID | POSIX_SPAWN_SETSIGDEF | POSIX_SPAWN_SETSIGMASK;
#ifdef __APPLE__
    flags |= POSIX_SPAWN_CLOEXEC_DEFAULT;
#endif
    sigset_t mask, defaults;
    sigemptyset(&mask);
    sigemptyset(&defaults);
    sigaddset(&defaults, SIGPIPE);
    sigaddset(&defaults, SIGTERM);
    sigaddset(&defaults, SIGCHLD);
    error = posix_spawnattr_setflags(&attr, flags);
    if (!error) error = posix_spawnattr_setsigmask(&attr, &mask);
    if (!error) error = posix_spawnattr_setsigdefault(&attr, &defaults);
    for (int i = 0; !error && i < 3; i++)
        error = posix_spawn_file_actions_adddup2(&actions, child[i], i);
#ifdef __GLIBC__
#if __GLIBC_PREREQ(2, 34)
    if (!error) error = posix_spawn_file_actions_addclosefrom_np(&actions, 3);
#endif
#endif
    if (!error && cwd) error = posix_spawn_file_actions_addchdir_np(&actions, cwd);
    if (!error) error = posix_spawnp(&job->leader, args[0], &actions, &attr, args, env);
    posix_spawn_file_actions_destroy(&actions);
    posix_spawnattr_destroy(&attr);
    return error;
}

// Borrow inherited strings for the duration of spawn. Never call setenv:
// concurrent jobs can supply different overrides for the same key.
static int launch_with_environment(Job *job, char **args, const char *cwd, int child[3],
                                   const uint8_t *overlay, size_t len) {
    if (!len) return launch(job, args, cwd, child, environ);
    if (!overlay || len > INT_MAX || memchr(overlay, 0, len)) return EINVAL;
    const uint8_t *equals = memchr(overlay, '=', len);
    if (!equals || equals == overlay) return EINVAL;
    size_t prefix = (size_t)(equals - overlay) + 1;
    size_t count = 0;
    while (environ[count]) count++;
    char **env = calloc(count + 2, sizeof(*env));
    if (!env) return ENOMEM;
    size_t used = 0;
    for (size_t i = 0; i < count; i++) {
        if (strncmp(environ[i], (const char *)overlay, prefix)) env[used++] = environ[i];
    }
    env[used] = strndup((const char *)overlay, len);
    int error = env[used] ? launch(job, args, cwd, child, env) : ENOMEM;
    free(env[used]);
    free(env);
    return error;
}

int64_t ccn_proc_spawn(const uint8_t *argv, size_t n, const uint8_t *cwd, size_t len,
                       uint64_t protocol, const uint8_t *overlay, size_t overlay_len) {
    if (!argv || !n || n > INT_MAX || !argv[0] || argv[n-1] || len >= PATH_MAX ||
        (len && (!cwd || memchr(cwd, 0, len)))) return -EINVAL;
    size_t count = 0;
    for (size_t i = 0; i < n; i++) if (!argv[i]) count++;
    char **args = calloc(count + 1, sizeof(*args));
    char *dir = len ? strndup((const char *)cwd, len) : NULL;
    Job *job = calloc(1, sizeof(*job));
    int error = ENOMEM;
    int child[] = {-1, -1, -1};
    if (job) for (int i = 0; i < 3; i++) job->fd[i] = -1;
    if (job && args && (!len || dir)) {
        size_t arg = 0;
        for (size_t i = 0; i < n; i++)
            if (!i || !argv[i-1]) args[arg++] = (char *)argv + i;
        error = channels(job, child, protocol != 0);
        if (!error) error = launch_with_environment(job, args, dir, child, overlay, overlay_len);
    }
    free(args);
    free(dir);
    for (int i = 0; i < 3; i++) drop_fd(&child[i]);
    if (error) {
        if (job) for (int i = 0; i < 3; i++) drop_fd(&job->fd[i]);
        free(job);
        return -error;
    }
    pthread_mutex_lock(&registry);
    job->handle = serial++;
    job->next = jobs;
    jobs = job;
    pthread_mutex_unlock(&registry);
    return (int64_t)job->handle;
}

static ssize_t write_input(int fd, const uint8_t *data, size_t n) {
#ifdef __APPLE__
    return write(fd, data, n);
#else
    // Consume only the SIGPIPE generated by this write. A process-wide
    // disposition change would also change unrelated jobs and the caller.
    sigset_t block, previous, pending;
    sigemptyset(&block);
    sigaddset(&block, SIGPIPE);
    if (pthread_sigmask(SIG_BLOCK, &block, &previous)) { errno = EIO; return -1; }
    ssize_t result = -1;
    if (!sigpending(&pending)) {
        result = write(fd, data, n);
        if (result < 0 && errno == EPIPE && !sigismember(&pending, SIGPIPE)) {
            while (sigtimedwait(&block, NULL, &(struct timespec){0}) < 0 && errno == EINTR) {}
            errno = EPIPE;
        }
    }
    int saved = errno;
    pthread_sigmask(SIG_SETMASK, &previous, NULL);
    errno = saved;
    return result;
#endif
}

// Only streaming commands use this nonblocking writer. Restore the inherited
// file description after each write (the caller may share stdout with us).
// Empty writes check for a disconnected consumer without advancing a frame.
int64_t ccn_proc_output(const uint8_t *data, size_t n) {
    int fd = STDOUT_FILENO;
    struct pollfd output = {.fd = fd, .events = POLLOUT};
    int ready = poll(&output, 1, 0);
    if (ready < 0) return errno == EINTR ? -1 : -2;
    if (output.revents & (POLLERR | POLLHUP | POLLNVAL)) return -2;
    if (!n) return 0;
    if (!ready) return -1;
    if (!data || n > INT_MAX) return -2;
#ifdef __APPLE__
    if (fcntl(fd, F_SETNOSIGPIPE, 1) < 0) return -2;
#endif
    int flags = fcntl(fd, F_GETFL);
    if (flags < 0 || fcntl(fd, F_SETFL, flags | O_NONBLOCK) < 0) return -2;
    ssize_t written = write_input(fd, data, n);
    int err = errno;
    if (fcntl(fd, F_SETFL, flags) < 0) return -2;
    if (written >= 0) return written;
    return err == EAGAIN || err == EINTR ? -1 : -2;
}

int64_t ccn_proc_io(uint64_t handle, uint64_t channel, uint8_t *data, size_t n) {
    if (channel > 2 || (n && !data) || n > INT_MAX) return -2;
    Job *job = acquire(handle);
    if (!job) return -2;
    int fd = job->fd[channel];
    ssize_t result = 0;
    if (!channel && !n) drop_fd(&job->fd[0]);
    else if (fd < 0 || !n) result = -2;
    else {
        result = channel ? read(fd, data, n) : write_input(fd, data, n);
        if (result < 0) result = errno == EAGAIN || errno == EWOULDBLOCK || errno == EINTR ? -1 : -2;
    }
    release(job);
    return result;
}

int64_t ccn_proc_disconnected(void) {
    struct pollfd input = {.fd = STDIN_FILENO, .events = POLLIN};
    int ready = poll(&input, 1, 0);
    if (ready <= 0) return ready < 0 && errno != EINTR;
    if (input.revents & (POLLERR | POLLHUP | POLLNVAL)) return 1;
    int bytes = 0;
    return (input.revents & POLLIN) && !ioctl(input.fd, FIONREAD, &bytes) && bytes == 0;
}

static int append(Table *table, Process row) {
    if (table->count == table->capacity) {
        size_t capacity = table->capacity ? 2 * table->capacity : 64;
        if (capacity > 262144) return -1;
        Process *rows = realloc(table->rows, capacity * sizeof(*rows));
        if (!rows) return -1;
        table->rows = rows;
        table->capacity = capacity;
    }
    table->rows[table->count++] = row;
    return 0;
}

#ifdef __APPLE__
static Process process_row(const struct kinfo_proc *info) {
    struct timeval birth = info->kp_proc.p_starttime;
    return (Process){.pid = info->kp_proc.p_pid, .parent = info->kp_eproc.e_ppid,
        .group = info->kp_eproc.e_pgid, .zombie = info->kp_proc.p_stat == SZOMB,
        .birth = (uint64_t)birth.tv_sec * 1000000 + birth.tv_usec};
}

static int observe(pid_t pid, Process *row) {
    int mib[] = {CTL_KERN, KERN_PROC, KERN_PROC_PID, pid};
    struct kinfo_proc entry;
    size_t size = sizeof(entry);
    if (sysctl(mib, 4, &entry, &size, NULL, 0)) return errno == ESRCH ? 0 : -1;
    if (!size) return 0;
    if (size != sizeof(entry)) return -1;
    *row = process_row(&entry);
    return 1;
}

static int inventory(Table *table) {
    int mib[] = {CTL_KERN, KERN_PROC, KERN_PROC_ALL};
    size_t size = 0;
    if (sysctl(mib, 3, NULL, &size, NULL, 0) || !size ||
        size > 262144 * sizeof(struct kinfo_proc)) return -1;
    size += 128 * sizeof(struct kinfo_proc);
    struct kinfo_proc *entries = malloc(size);
    if (!entries) return -1;
    int result = sysctl(mib, 3, entries, &size, NULL, 0);
    if (size % sizeof(*entries)) result = -1;
    for (size_t i = 0; !result && i < size / sizeof(*entries); i++) {
        Process row = process_row(entries + i);
        if (row.pid <= 1) continue;
        row.session = getsid(row.pid);
        if (row.session < 0) {
            if (errno == ESRCH) row.session = 0;
            else result = -1;
        }
        if (!result) result = append(table, row);
    }
    free(entries);
    return result;
}
#else
// The command field in /proc/PID/stat may contain whitespace, ')' or newlines.
static int observe(pid_t pid, Process *row) {
    char path[64], stat[4096];
    snprintf(path, sizeof(path), "/proc/%d/stat", pid);
    int fd = open(path, O_RDONLY | O_CLOEXEC);
    if (fd < 0) return errno == ENOENT || errno == ESRCH ? 0 : -1;
    ssize_t n = read(fd, stat, sizeof(stat) - 1);
    int saved = errno;
    close(fd);
    if (n <= 0) return n < 0 && saved == ESRCH ? 0 : -1;
    stat[n] = 0;
    char *end = strrchr(stat, ')'), state;
    unsigned long long birth;
    if (!end || sscanf(end + 1, " %c %d %d %d %*s %*s %*s %*s %*s %*s %*s"
                       " %*s %*s %*s %*s %*s %*s %*s %*s %llu",
                       &state, &row->parent, &row->group, &row->session, &birth) != 5) return -1;
    row->pid = pid;
    row->birth = birth;
    row->zombie = state == 'Z' || state == 'X';
    return 1;
}

static int inventory(Table *table) {
    DIR *proc = opendir("/proc");
    if (!proc) return -1;
    int result = 0;
    while (!result) {
        errno = 0;
        struct dirent *entry = readdir(proc);
        if (!entry) {
            if (errno) result = -1;
            break;
        }
        char *end;
        long pid = strtol(entry->d_name, &end, 10);
        if (*end || pid <= 1 || pid > INT_MAX) continue;
        Process row = {0};
        int found = observe((pid_t)pid, &row);
        if (found < 0) result = -1;
        if (found > 0) result = append(table, row);
    }
    closedir(proc);
    return result;
}
#endif

static int same_process(Process known) {
    Process current;
    int found = observe(known.pid, &current);
    if (found <= 0) return found;
    return !current.zombie && current.pid == known.pid && current.birth == known.birth;
}

static int signal_owned(Process row, int sig) {
    if (row.pid <= 1 || row.pid == getpid()) return -1;
#ifdef __linux__
    int fd = syscall(SYS_pidfd_open, row.pid, 0);
    if (fd < 0) return errno == ESRCH ? 0 : -1;
#endif
    int result = same_process(row);
    if (result > 0) {
#ifdef __linux__
        result = syscall(SYS_pidfd_send_signal, fd, sig, NULL, 0);
#else
        result = kill(row.pid, sig);
#endif
        if (result < 0 && errno == ESRCH) result = 0;
    }
#ifdef __linux__
    close(fd);
#endif
    return result;
}

// A fresh session cannot be joined from outside. Retain the birth identities
// of descendants that subsequently detach, and follow their children too.
static int track(Job *job) {
    Table all = {0}, found = {0};
    int result = inventory(&all);
    int observer = 0;
    for (size_t i = 0; !result && i < all.count; i++) {
        Process *row = &all.rows[i];
        if (row->pid == getpid()) observer = 1;
        // Only the pinned leader may remain a zombie when close succeeds.
        // Keep orphaned descendants visible until their new parent reaps them.
        if (row->zombie && row->pid == job->leader) continue;
        row->owned = row->session == job->leader || row->group == job->leader;
        for (size_t j = 0; !row->owned && j < job->known.count; j++) {
            Process prior = job->known.rows[j];
            row->owned = prior.pid == row->pid && prior.birth == row->birth;
        }
        if (row->owned) result = append(&found, *row);
    }
    if (!observer && getpid() != 1) result = -1;
    for (size_t j = 0; !result && j < found.count; j++) {
        Process parent = found.rows[j];
        for (size_t i = 0; !result && i < all.count; i++) {
            Process *row = &all.rows[i];
            if (row->owned || row->parent != parent.pid) continue;
            // Revalidate the parent across a non-atomic /proc scan.
            int live = same_process(parent);
            if (live < 0) result = -1;
            if (live <= 0) continue;
            row->owned = 1;
            result = append(&found, *row);
        }
    }
    free(all.rows);
    if (result) free(found.rows);
    else {
        free(job->known.rows);
        job->known = found;
    }
    return result;
}

// WNOWAIT keeps the kernel from recycling the session/PGID while we still
// rely on the spawn fact. ECHILD invalidates that authority immediately.
static int leader_status(Job *job) {
    siginfo_t info = {0};
    int result;
    do result = waitid(P_PID, job->leader, &info, WEXITED | WNOHANG | WNOWAIT);
    while (result < 0 && errno == EINTR);
    if (result < 0) return -2;
    if (!info.si_pid) return -1;
    return info.si_code == CLD_EXITED ? info.si_status : 128 + info.si_status;
}

static int64_t millis(void) {
    struct timespec now;
    if (clock_gettime(CLOCK_MONOTONIC, &now)) return -1;
    return (int64_t)now.tv_sec * 1000 + now.tv_nsec / 1000000;
}

// Sample immediately before a cooperative shutdown. Once stdin closes, the
// leader may exit and leave a detached child without a traceable parent.
int64_t ccn_proc_capture(uint64_t handle) {
    Job *job = acquire(handle);
    if (!job) return -1;
    int status = leader_status(job);
    int result = status == -2 ? -1 : track(job);
    if (status != -1) result = -1;
    release(job);
    return result;
}

int64_t ccn_proc_poll(uint64_t handle) {
    Job *job = acquire(handle);
    if (!job) return -2;
    int status = leader_status(job);
    int64_t now = millis();
    if (status != -2 && (now < 0 || now >= job->next_sample ||
                        (status >= 0 && !job->sampled_exit))) {
        // A failed sample retains all known identities and is due again on
        // the next poll. Closing always requires a fresh, complete sample.
        if (track(job)) job->next_sample = 0;
        else {
            job->next_sample = now + 50;
            job->sampled_exit = status >= 0;
        }
    }
    release(job);
    return status;
}

static int stop_tree(Job *job) {
    int64_t start = millis();
    if (start < 0) return -1;
    int sent_term = 0;
    for (;;) {
        int status = leader_status(job);
        if (status == -2) return -1;
        int verified = !track(job);
        if (verified && status >= 0 && !job->known.count) return 0;
        int64_t now = millis();
        if (now < start || now - start >= 3000) return -1;
        int sig = now - start >= 1000 ? SIGKILL : SIGTERM;
        if (!sent_term || sig == SIGKILL) {
            // Only the pinned leader's original group is safe to address as a
            // group. Other groups require a fresh birth check for each PID.
            for (size_t i = 0; i < job->known.count; i++) {
                Process row = job->known.rows[i];
                if (!row.zombie && row.group != job->leader) signal_owned(row, sig);
            }
            if (job->leader > 1) kill(-job->leader, sig);
            sent_term = 1;
        }
        ccn_proc_pause();
    }
}

static void *reap_later(void *arg) {
    pid_t pid = (pid_t)(intptr_t)arg;
    while (waitpid(pid, NULL, 0) < 0 && errno == EINTR) {}
    return NULL;
}

int64_t ccn_proc_close(uint64_t handle) {
    Job *job = acquire(handle);
    if (!job) return -1;
    pthread_mutex_lock(&registry);
    Job **slot = &jobs;
    while (*slot != job) slot = &(*slot)->next;
    *slot = job->next;
    pthread_mutex_unlock(&registry);
    for (int i = 0; i < 3; i++) drop_fd(&job->fd[i]);
    int result = stop_tree(job);
    pid_t child;
    do child = waitpid(job->leader, NULL, WNOHANG); while (child < 0 && errno == EINTR);
    if (!child) {
        // An uninterruptible process must not block the cancelling caller.
        pthread_t thread;
        if (!pthread_create(&thread, NULL, reap_later, (void *)(intptr_t)job->leader))
            pthread_detach(thread);
    }
    if (child != job->leader) result = -1;
    free(job->known.rows);
    free(job);
    return result;
}

// A signal must never bypass the owner's drain/stop/reap path.
static volatile sig_atomic_t interrupted;
static void interrupt_job(int sig) { interrupted = sig; }

int64_t ccn_proc_interrupt(uint64_t install) {
    if (install) {
        struct sigaction action = {.sa_handler = interrupt_job};
        sigemptyset(&action.sa_mask);
        if (sigaction(SIGTERM, &action, NULL) || sigaction(SIGINT, &action, NULL)) return -1;
    }
    return interrupted;
}

int64_t ccn_proc_ready(uint64_t timeout_ms) {
    if (timeout_ms > INT_MAX) return -1;
    struct pollfd input = {.fd = STDIN_FILENO, .events = POLLIN};
    int ready = poll(&input, 1, (int)timeout_ms);
    return ready < 0 && errno == EINTR ? 0 : ready;
}
