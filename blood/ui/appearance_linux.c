#include <stdint.h>

// Linux is a headless verification host. It has no application appearance.
uint64_t ccn_system_dark(void) { return 0; }
uint64_t ccn_reduced_motion(void) { return 0; }
uint64_t ccn_titlebar_inset(void) { return 0; }
