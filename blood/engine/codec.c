#include <stdint.h>
#include <zstd.h>

// Reserve one extra streaming output buffer for the tail and frame overhead.
uint64_t ccn_zstd_bound(uint64_t size) {
    if (size > SIZE_MAX) return 0;
    size_t bound = ZSTD_compressBound((size_t)size);
    size_t tail = ZSTD_CStreamOutSize();
    if (!bound || ZSTD_isError(bound) || bound > SIZE_MAX - tail) return 0;
    return bound + tail;
}

// Rust's encode_all does not pledge the input size. A one-shot encoder would
// embed it in the frame and change object identities even at the same level.
static size_t encode(ZSTD_CStream *stream, ZSTD_inBuffer *in, ZSTD_outBuffer *out) {
    if (ZSTD_isError(ZSTD_initCStream(stream, 9))) return 0;
    while (in->pos < in->size) {
        size_t before = in->pos;
        size_t written = out->pos;
        size_t status = ZSTD_compressStream(stream, out, in);
        if (ZSTD_isError(status) || out->pos == out->size) return 0;
        if (in->pos == before && out->pos == written) return 0;
    }
    for (;;) {
        size_t written = out->pos;
        size_t remaining = ZSTD_endStream(stream, out);
        if (!remaining) return out->pos;
        if (ZSTD_isError(remaining) || out->pos == written) return 0;
    }
}

// Blood passes each slice as a pointer followed by its byte count.
// Every successful frame has a header, so zero unambiguously signals failure.
uint64_t ccn_zstd_compress(const uint8_t *src, size_t len, uint8_t *dst, size_t cap) {
    ZSTD_CStream *stream = ZSTD_createCStream();
    if (!stream) return 0;
    ZSTD_inBuffer input = { src, len, 0 };
    ZSTD_outBuffer output = { dst, cap, 0 };
    size_t size = encode(stream, &input, &output);
    ZSTD_freeCStream(stream);
    return size;
}
