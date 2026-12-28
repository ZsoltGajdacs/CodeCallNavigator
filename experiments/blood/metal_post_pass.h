#pragma once
#import <Metal/Metal.h>

typedef void (*Pass)(void*,void*,void*,void*,uint32_t,uint32_t,float);
extern void blood_mac_set_post_pass(uint64_t,Pass,void*);
extern void *blood_mac_nswindow(uint64_t);
extern uint64_t blood_ui_read_pixels(uint64_t,uint8_t*,uint64_t);
typedef struct { float x, y; } CanvasPoint;
typedef struct { uint32_t width, height; float backing; } Viewport;

static void drawOverlay(id<MTLCommandBuffer>, id<MTLTexture>, Viewport);

// Blood's UiMetalPostPassFn supplies the context and device as well as the frame.
static void overlay(void *ctx, void *dev, void *command, void *texture,
                    uint32_t w, uint32_t h, float backing) {
    drawOverlay((__bridge id<MTLCommandBuffer>)command, (__bridge id<MTLTexture>)texture,
                (Viewport){w,h,backing});
}
