#include <stdint.h>

// No Metal post-pass on Linux. Let the caller choose the SDK renderer.
uint64_t ccn_graph_attach(uint64_t host) {
    (void)host;
    return 0;
}

uint64_t ccn_graph_upload(uint64_t handle, const float *items, uint64_t count) {
    (void)handle;
    (void)items;
    (void)count;
    return 0;
}

uint64_t ccn_graph_count(uint64_t handle) {
    (void)handle;
    return UINT64_MAX;
}

uint64_t ccn_graph_detach(uint64_t handle) {
    (void)handle;
    return 0;
}
