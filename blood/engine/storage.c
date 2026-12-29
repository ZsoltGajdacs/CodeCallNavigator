// Unix filesystem operations for the graph library. Keep naming, transaction
// ordering and retention decisions in Blood. Never follow a library link.
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#include "companions.h"

static int copy_path(char path[PATH_MAX], const uint8_t *raw, size_t n) {
    if (!n || n >= PATH_MAX || raw[0] != '/' || memchr(raw, 0, n)) return -1;
    memcpy(path, raw, n);
    path[n] = 0;
    return 0;
}

// Walk one directory descriptor at a time. Even if a parent is renamed,
// subsequent operations stay anchored to the opened directory.
static int directory_fd(char *path, int create) {
    const int flags = O_RDONLY | O_CLOEXEC | O_DIRECTORY | O_NOFOLLOW;
    int fd = open("/", flags);
    char *rest = NULL;
    for (char *p = strtok_r(path, "/", &rest); p && fd >= 0; p = strtok_r(NULL, "/", &rest)) {
        if (!strcmp(p, ".") || !strcmp(p, "..")) {
            close(fd);
            errno = EINVAL;
            return -1;
        }
        int next = openat(fd, p, flags);
        if (next < 0 && errno == ENOENT && create) {
            int created = mkdirat(fd, p, 0700);
            if (created == 0 ? fsync(fd) == 0 : errno == EEXIST)
                next = openat(fd, p, flags);
        }
        int saved = errno;
        close(fd);
        errno = saved;
        fd = next;
    }
    return fd;
}

static int parent_fd(const uint8_t *raw, size_t n, char path[PATH_MAX], char **name) {
    errno = EINVAL;
    if (copy_path(path, raw, n)) return -1;
    char *split = strrchr(path, '/');
    *split = 0;
    *name = split + 1;
    if (!**name || !strcmp(*name, ".") || !strcmp(*name, "..")) return -1;
    return directory_fd(path, 0);
}

static int regular(const struct stat *info) {
    return S_ISREG(info->st_mode) && info->st_nlink == 1;
}

static int existing(int parent, const char *name) {
    struct stat info;
    if (fstatat(parent, name, &info, AT_SYMLINK_NOFOLLOW)) return errno == ENOENT ? 0 : -1;
    return regular(&info) ? 1 : -1;
}

int64_t ccn_file_dir(const uint8_t *raw, size_t n, uint64_t create) {
    char path[PATH_MAX];
    if (copy_path(path, raw, n)) return -1;
    int fd = directory_fd(path, create != 0);
    return fd < 0 ? -1 : close(fd);
}

int64_t ccn_file_real(const uint8_t *raw, size_t n, uint8_t *out, size_t cap) {
    char path[PATH_MAX], resolved[PATH_MAX];
    if (copy_path(path, raw, n) || !realpath(path, resolved)) return -1;
    size_t size = strlen(resolved);
    if (size > cap) return -1;
    memcpy(out, resolved, size);
    return (int64_t)size;
}

int64_t ccn_file_status(const uint8_t *raw, size_t n, uint64_t remove_file) {
    char path[PATH_MAX], *name;
    int dir = parent_fd(raw, n, path, &name);
    if (dir < 0) return errno == ENOENT ? 0 : -1;
    int result = existing(dir, name);
    if (result > 0 && remove_file && (unlinkat(dir, name, 0) || fsync(dir))) result = -1;
    close(dir);
    return result;
}

int64_t ccn_file_open(const uint8_t *raw, size_t n, uint64_t mode) {
    char path[PATH_MAX], *name;
    int dir = parent_fd(raw, n, path, &name);
    if (dir < 0) return -1;
    int flags = O_CLOEXEC | O_NOFOLLOW | O_NONBLOCK | (mode == 2 ? O_RDWR | O_CREAT : O_RDONLY);
    int fd = openat(dir, name, flags, 0600);
    close(dir);
    if (fd < 0) return -1;
    struct stat info;
    if (fstat(fd, &info) || !regular(&info)) {
        close(fd);
        return -1;
    }
    if (!mode || !flock(fd, LOCK_NB | (mode == 1 ? LOCK_SH : LOCK_EX))) return fd;
    int busy = errno == EWOULDBLOCK;
    close(fd);
    if (busy) nanosleep(&(struct timespec){.tv_nsec = 10000000}, NULL);
    return busy ? -2 : -1;
}

void ccn_file_close(uint64_t fd) { close((int)fd); }

int64_t ccn_file_size(uint64_t fd) {
    struct stat info;
    return fstat((int)fd, &info) ? -1 : info.st_size;
}

int64_t ccn_file_source_read(uint64_t fd, uint64_t start, uint8_t *out, size_t n) {
    if (start > INT64_MAX || n > INT64_MAX - start) return -1;
    size_t offset = 0;
    while (offset < n) {
        ssize_t size = pread((int)fd, out + offset, n - offset, (off_t)(start + offset));
        if (size < 0 && errno == EINTR) continue;
        if (size <= 0) return -1;
        offset += size;
    }
    return 0;
}

int64_t ccn_file_read(uint64_t fd, uint8_t *out, size_t n) {
    if (ccn_file_source_read(fd, 0, out, n) != 0) return -1;
    return ccn_file_size(fd) == (int64_t)n ? 0 : -1;
}

static int flush_data(int fd, const uint8_t *bytes, size_t len) {
    while (len) {
        ssize_t n = write(fd, bytes, len);
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) return -1;
        bytes += n;
        len -= n;
    }
    return fsync(fd);
}

int64_t ccn_file_write(const uint8_t *raw, size_t n, const uint8_t *data, size_t len) {
    char path[PATH_MAX], *name, tmp[64];
    int dir = parent_fd(raw, n, path, &name);
    if (dir < 0) return -1;
    int result = -1;
    if (existing(dir, name) < 0) goto done;
    snprintf(tmp, sizeof tmp, ".ccn-%08x%08x.tmp", arc4random(), arc4random());
    int fd = openat(dir, tmp, O_WRONLY | O_CLOEXEC | O_EXCL | O_CREAT, 0600);
    if (fd < 0) goto done;
    int err = flush_data(fd, data, len);
    if (close(fd) || err || renameat(dir, tmp, dir, name)) unlinkat(dir, tmp, 0);
    else result = fsync(dir);
done:
    close(dir);
    return result;
}

int64_t ccn_file_list(const uint8_t *raw, size_t n, uint8_t *out, size_t cap) {
    char path[PATH_MAX];
    if (copy_path(path, raw, n)) return -1;
    int fd = directory_fd(path, 0);
    if (fd < 0) return -1;
    DIR *dir = fdopendir(fd);
    if (!dir) { close(fd); return -1; }
    size_t used = 0;
    errno = 0;
    struct dirent *entry;
    while ((entry = readdir(dir))) {
        if (!strcmp(entry->d_name, ".") || !strcmp(entry->d_name, "..")) continue;
        size_t len = strlen(entry->d_name) + 1;
        if (used + len <= cap) memcpy(out + used, entry->d_name, len);
        used += len;
    }
    int error = errno;
    closedir(dir);
    return error ? -1 : (int64_t)used;
}

int64_t ccn_file_companion(uint64_t index, uint8_t *out, size_t cap) {
    if (index >= 3) return -1;
    if (cap >= ccn_sizes[index]) memcpy(out, ccn_companions[index], ccn_sizes[index]);
    return (int64_t)ccn_sizes[index];
}

// Inspect directories without following links, reserve a new generation
// exclusively, or flush an existing regular file and its directory entry.
int64_t ccn_file_ensure(const uint8_t *raw, size_t n, uint64_t op) {
    char path[PATH_MAX], *name;
    int dir = parent_fd(raw, n, path, &name);
    if (dir < 0) return !op && errno == ENOENT ? 0 : -1;
    struct stat info;
    int result = -1;
    if (!op) {
        if (fstatat(dir, name, &info, AT_SYMLINK_NOFOLLOW)) {
            if (errno == ENOENT) result = 0;
        } else if (S_ISDIR(info.st_mode)) result = 1;
        else if (regular(&info)) result = 0;
    } else {
        int flags = O_CLOEXEC | O_NOFOLLOW | O_NONBLOCK | O_RDWR;
        if (op == 1) flags |= O_CREAT | O_EXCL;
        int fd = openat(dir, name, flags, 0600);
        if (fd >= 0) {
            if (!fstat(fd, &info) && regular(&info) && !fsync(fd)) result = fsync(dir);
            if (close(fd)) result = -1;
        }
    }
    close(dir);
    return result;
}

// Worktree files can be hard-linked and need not be UTF-8. Keep the final
// open and readlink anchored to the same parent descriptor. Never follow a
// component into another checkout and never block on a FIFO.
static void source_number(uint8_t *out, uint64_t value) {
    for (unsigned i = 0; i < 8; ++i) out[i] = (uint8_t)(value >> (8 * i));
}

int64_t ccn_file_source_open(const uint8_t *raw, size_t n, uint8_t *out, size_t cap) {
    char path[PATH_MAX], *name;
    int dir = parent_fd(raw, n, path, &name);
    if (dir < 0) return errno == ENOENT || errno == ENOTDIR || errno == ELOOP ? -1 : -5;
    int fd = openat(dir, name, O_RDONLY | O_NONBLOCK | O_CLOEXEC | O_NOFOLLOW);
    int error = errno;
    if (fd < 0 && error == ELOOP && cap > 8) {
        ssize_t size = readlinkat(dir, name, (char *)out + 8, cap - 8);
        close(dir);
        if (size < 0 || (size_t)size == cap - 8) return -5;
        source_number(out, (uint64_t)size);
        return -4;
    }
    close(dir);
    if (fd < 0) return error == ENOENT ? -1 : error == ENXIO ? -3 : -5;
    struct stat info;
    int status = fstat(fd, &info);
    if (!status && S_ISREG(info.st_mode)) return fd;
    close(fd);
    return status ? -5 : S_ISDIR(info.st_mode) ? -2 : -3;
}

int64_t ccn_file_source_stamp(uint64_t fd, uint8_t *out, size_t cap) {
    struct stat info;
    if (cap != 64 || fstat((int)fd, &info) || !S_ISREG(info.st_mode)) return -1;
#ifdef __APPLE__
    struct timespec modified = info.st_mtimespec, changed = info.st_ctimespec;
#else
    struct timespec modified = info.st_mtim, changed = info.st_ctim;
#endif
    const uint64_t fields[] = {info.st_dev, info.st_ino, info.st_size, info.st_mode,
        modified.tv_sec, modified.tv_nsec, changed.tv_sec, changed.tv_nsec};
    for (size_t i = 0; i < 8; ++i) source_number(out + 8*i, fields[i]);
    return 0;
}
