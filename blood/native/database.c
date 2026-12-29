// SQLite owns the database, prepared statements and query lifetimes. Blood
// owns the schema, transaction boundaries and conversion to domain records.
#include <sqlite3.h>
#include <limits.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    uint8_t *bytes;
    size_t size, capacity;
} Buffer;

typedef struct Connection {
    uint64_t id;
    sqlite3 *db;
    int busy;
    Buffer rows;
    struct Connection *next;
} Connection;

// Keep pointers inside C. Reject stale and concurrent use of the same handle,
// while unrelated connections remain free to unblock one another.
static pthread_mutex_t registry = PTHREAD_MUTEX_INITIALIZER;
static Connection *connections;
static uint64_t next_id = 1;

static Connection *acquire(uint64_t id) {
    pthread_mutex_lock(&registry);
    Connection *conn = connections;
    while (conn && conn->id != id) conn = conn->next;
    if (conn && conn->busy) conn = NULL;
    if (conn) conn->busy = 1;
    pthread_mutex_unlock(&registry);
    return conn;
}

static void release(Connection *conn) {
    pthread_mutex_lock(&registry);
    conn->busy = 0;
    pthread_mutex_unlock(&registry);
}

static uint64_t error(uint8_t *out, size_t cap, const char *why) {
    if (cap) snprintf((char *)out, cap, "%s", why);
    return 0;
}

static char *filename(const uint8_t *path, size_t len, int immutable) {
    if (!len || len > INT_MAX || path[0] != '/' || memchr(path, 0, len)) return NULL;
    if (!immutable) return strndup((const char *)path, len);
    // Encode every byte except separators so query markers, percent signs
    // and non-ASCII names cannot be interpreted as URI parameters.
    const char *hex = "0123456789ABCDEF";
    char *uri = malloc(3 * len + sizeof("file:?immutable=1"));
    if (!uri) return NULL;
    memcpy(uri, "file:", 5);
    char *p = uri + 5;
    for (size_t i = 0; i < len; ++i) {
        if (path[i] == '/') *p++ = '/';
        else {
            *p++ = '%';
            *p++ = hex[path[i] >> 4];
            *p++ = hex[path[i] & 15];
        }
    }
    strcpy(p, "?immutable=1");
    return uri;
}

uint64_t ccn_sql_open(const uint8_t *path, size_t len, uint64_t mode, uint8_t *out, size_t cap) {
    const int flags[] = {SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, SQLITE_OPEN_READONLY,
                         SQLITE_OPEN_READWRITE, SQLITE_OPEN_READONLY | SQLITE_OPEN_URI};
    if (mode >= 4) return error(out, cap, "Invalid SQLite mode");
    char *name = filename(path, len, mode == 3);
    if (!name) return error(out, cap, "Invalid absolute SQLite path");
    sqlite3 *db = NULL;
    int rc = sqlite3_open_v2(name, &db, flags[mode] | SQLITE_OPEN_NOFOLLOW, NULL);
    free(name);
    if (rc == SQLITE_OK) rc = sqlite3_busy_timeout(db, 5000);
    if (rc != SQLITE_OK) {
        error(out, cap, db ? sqlite3_errmsg(db) : sqlite3_errstr(rc));
        sqlite3_close(db);
        return 0;
    }
    if ((flags[mode] & SQLITE_OPEN_READWRITE) && sqlite3_db_readonly(db, "main") != 0) {
        sqlite3_close(db);
        return error(out, cap, "SQLite write access unavailable");
    }
    Connection *conn = calloc(1, sizeof(*conn));
    if (!conn) {
        sqlite3_close(db);
        return error(out, cap, "SQLite connection allocation failed");
    }
    conn->db = db;
    pthread_mutex_lock(&registry);
    uint64_t id = conn->id = next_id++;
    conn->next = connections;
    connections = conn;
    pthread_mutex_unlock(&registry);
    return id;
}

uint64_t ccn_sql_close(uint64_t id, uint8_t *out, size_t cap) {
    Connection *conn = acquire(id);
    if (!conn) return error(out, cap, "Closed or busy SQLite connection");
    if (sqlite3_close(conn->db) != SQLITE_OK) {
        error(out, cap, sqlite3_errmsg(conn->db));
        release(conn);
        return 0;
    }
    pthread_mutex_lock(&registry);
    Connection **slot = &connections;
    while (*slot != conn) slot = &(*slot)->next;
    *slot = conn->next;
    pthread_mutex_unlock(&registry);
    free(conn->rows.bytes);
    free(conn);
    return 1;
}

// Cell wire format in either direction: one tag followed by nothing (NULL),
// an i64, or a u64 byte length and unmodified UTF-8/blob bytes. Integers
// are little endian. Empty blobs and text remain distinct from SQL NULL.
enum { CELL_NULL, CELL_INT, CELL_TEXT, CELL_BLOB };
enum { EXECUTE, QUERY, BATCH };

static int bind_cells(sqlite3_stmt *stmt, const uint8_t *p, size_t n) {
    for (int i = 1; i <= sqlite3_bind_parameter_count(stmt); ++i) {
        if (!n) return SQLITE_RANGE;
        uint8_t tag = *p++;
        --n;
        int rc;
        if (tag == CELL_NULL) {
            rc = sqlite3_bind_null(stmt, i);
        } else {
            if (n < 8) return SQLITE_MISMATCH;
            uint64_t bits = 0;
            for (int j = 0; j < 8; ++j) bits |= (uint64_t)*p++ << (8*j);
            n -= 8;
            if (tag == CELL_INT) {
                rc = sqlite3_bind_int64(stmt, i, (sqlite3_int64)bits);
            } else {
                if (bits > n || bits > INT_MAX) return SQLITE_TOOBIG;
                if (tag == CELL_TEXT) rc = sqlite3_bind_text(stmt, i, (const char *)p, (int)bits, SQLITE_STATIC);
                else if (tag == CELL_BLOB) rc = sqlite3_bind_blob(stmt, i, p, (int)bits, SQLITE_STATIC);
                else return SQLITE_MISMATCH;
                n -= bits;
                p += bits;
            }
        }
        if (rc != SQLITE_OK) return rc;
    }
    return n ? SQLITE_RANGE : SQLITE_OK;
}

static int append(Buffer *b, const void *src, size_t bytes) {
    if (!bytes) return 1;
    if (!src || bytes > SIZE_MAX - b->size) return 0;
    size_t need = b->size + bytes;
    if (need > b->capacity) {
        size_t cap = b->capacity ? b->capacity : 256;
        while (cap < need && cap <= SIZE_MAX / 2) cap *= 2;
        if (cap < need) return 0;
        uint8_t *next = realloc(b->bytes, cap);
        if (!next) return 0;
        b->capacity = cap;
        b->bytes = next;
    }
    memcpy(b->bytes + b->size, src, bytes);
    b->size += bytes;
    return 1;
}

static int number(Buffer *b, uint64_t value) {
    uint8_t data[8];
    for (int j = 0; j < 8; ++j) data[j] = (uint8_t)(value >> (8*j));
    return append(b, data, sizeof(data));
}

static int emit_row(sqlite3_stmt *stmt, Buffer *rows) {
    int width = sqlite3_column_count(stmt);
    if (!number(rows, width)) return SQLITE_NOMEM;
    for (int i = 0; i < width; ++i) {
        uint8_t tag;
        switch (sqlite3_column_type(stmt, i)) {
            case SQLITE_NULL: tag = CELL_NULL; break;
            case SQLITE_INTEGER: tag = CELL_INT; break;
            case SQLITE_TEXT: tag = CELL_TEXT; break;
            case SQLITE_BLOB: tag = CELL_BLOB; break;
            default: return SQLITE_MISMATCH;
        }
        if (!append(rows, &tag, 1)) return SQLITE_NOMEM;
        if (tag == CELL_INT) {
            if (!number(rows, sqlite3_column_int64(stmt, i))) return SQLITE_NOMEM;
        } else if (tag != CELL_NULL) {
            const void *p = tag == CELL_TEXT ? sqlite3_column_text(stmt, i) : sqlite3_column_blob(stmt, i);
            int bytes = sqlite3_column_bytes(stmt, i);
            if (!p && sqlite3_errcode(sqlite3_db_handle(stmt)) == SQLITE_NOMEM) return SQLITE_NOMEM;
            if (!number(rows, bytes) || !append(rows, p, bytes)) return SQLITE_NOMEM;
        }
    }
    return SQLITE_OK;
}

static int run_statement(Connection *conn, const char *sql, int len, const uint8_t *params,
                         size_t size, int query) {
    sqlite3_stmt *stmt = NULL;
    const char *tail;
    int rc = sqlite3_prepare_v2(conn->db, sql, len, &stmt, &tail);
    if (rc != SQLITE_OK) return rc;
    if (!stmt) return SQLITE_MISUSE;
    while (tail < sql + len && strchr(" \r\n\t", *tail)) ++tail;
    rc = tail == sql + len ? bind_cells(stmt, params, size) : SQLITE_MISUSE;
    if (rc == SQLITE_OK && !query && sqlite3_column_count(stmt)) rc = SQLITE_MISMATCH;
    if (rc == SQLITE_OK) {
        while ((rc = sqlite3_step(stmt)) == SQLITE_ROW) {
            rc = emit_row(stmt, &conn->rows);
            if (rc != SQLITE_OK) break;
        }
        if (rc == SQLITE_DONE) rc = SQLITE_OK;
    }
    int finalized = sqlite3_finalize(stmt);
    return rc == SQLITE_OK ? finalized : rc;
}

// Zero indicates an error. Success returns one plus the row byte length or
// modified row count, so a query or mutation returning zero is unambiguous.
uint64_t ccn_sql_run(uint64_t id, uint64_t mode, const uint8_t *sql, size_t len,
                     const uint8_t *params, size_t size, uint8_t *out, size_t cap) {
    if (!len || len > INT_MAX || memchr(sql, 0, len) || mode > BATCH)
        return error(out, cap, "Invalid SQLite statement");
    Connection *conn = acquire(id);
    if (!conn) return error(out, cap, "Closed or busy SQLite connection");
    if (conn->rows.size) {
        release(conn);
        return error(out, cap, "Unread SQLite result");
    }
    int rc;
    if (mode == BATCH) {
        char *batch = strndup((const char *)sql, len);
        rc = batch ? sqlite3_exec(conn->db, batch, NULL, NULL, NULL) : SQLITE_NOMEM;
        free(batch);
    } else {
        rc = run_statement(conn, (const char *)sql, (int)len, params, size, mode == QUERY);
    }
    uint64_t result = 0;
    if (rc != SQLITE_OK) {
        error(out, cap, sqlite3_errcode(conn->db) == rc ? sqlite3_errmsg(conn->db) : sqlite3_errstr(rc));
        free(conn->rows.bytes);
        conn->rows = (Buffer){0};
    } else if (mode == QUERY) result = conn->rows.size + 1;
    else result = (uint64_t)sqlite3_changes64(conn->db) + 1;
    release(conn);
    return result;
}

uint64_t ccn_sql_read(uint64_t id, uint8_t *out, size_t cap) {
    Connection *conn = acquire(id);
    if (!conn) return 0;
    int match = cap == conn->rows.size;
    if (match && cap) memcpy(out, conn->rows.bytes, cap);
    release(conn);
    return match;
}

uint64_t ccn_sql_free(uint64_t id) {
    Connection *conn = acquire(id);
    if (!conn) return 0;
    free(conn->rows.bytes);
    conn->rows = (Buffer){0};
    release(conn);
    return 1;
}
