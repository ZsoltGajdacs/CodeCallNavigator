#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#include <math.h>
#include <stdint.h>

typedef void (*GraphPass)(void *, void *, void *, void *, uint32_t, uint32_t, float);
extern void blood_mac_set_post_pass(uint64_t host, GraphPass pass, void *context);

// The SDK has already composited the cards. Paint behind them, traversing
// the supplied painter's list backwards and finishing with an opaque canvas.
static NSString *const graphShader =
    @"#include <metal_stdlib>\n"
    "using namespace metal;\n"
    "struct Frame { float2 size; float scale; uint count; };\n"
    "struct Primitive {\n"
    "    float4 position [[position]];\n"
    "    float4 ink [[flat]];\n"
    "    float3 distances;\n"
    "    float2 capsule [[flat]];\n"
    "    uint shape [[flat]];\n"
    "};\n"
    "float side(float2 a, float2 b, float2 p) {\n"
    "    float2 d = b - a;\n"
    "    return dot(float2(-d.y,d.x),p-a) / max(length(d),0.00001f);\n"
    "}\n"
    "vertex Primitive graph_vertex(uint vid [[vertex_id]], uint instance [[instance_id]],\n"
    "                              device const float4 *data [[buffer(0)]],\n"
    "                              constant Frame &f [[buffer(1)]]) {\n"
    "    Primitive out;\n"
    "    out.distances = float3(0);\n"
    "    out.capsule = float2(0);\n"
    "    float2 uv = float2(vid & 1u, vid >> 1u);\n"
    "    float2 p;\n"
    "    if (instance == f.count) {\n"
    "        p = uv * f.size;\n"
    "        out.shape = 2;\n"
    "        out.ink = float4(data[1].rgb,1);\n"
    "    } else {\n"
    "        uint index = 2 + 3 * (f.count - 1 - instance);\n"
    "        float4 ab = data[index];\n"
    "        float4 cw = data[index+1];\n"
    "        float4 ink = data[index+2];\n"
    "        out.ink = float4(ink.rgb * ink.a,ink.a);\n"
    "        float2 a = (data[0].xy + ab.xy) * f.scale;\n"
    "        float2 b = (data[0].xy + ab.zw) * f.scale;\n"
    "        if (cw.w == 0) {\n"
    "            out.shape = 0;\n"
    "            float len = length(b-a);\n"
    "            float2 axis = len > 0 ? (b-a)/len : float2(1,0);\n"
    "            float radius = cw.z * f.scale * 0.5f;\n"
    "            float2 q = (uv * 2 - 1) * (float2(len*0.5f,0) + radius + 1);\n"
    "            p = (a+b)*0.5f + axis*q.x + float2(-axis.y,axis.x)*q.y;\n"
    "            out.distances = float3(q,0);\n"
    "            out.capsule = float2(len*0.5f,radius);\n"
    "        } else {\n"
    "            out.shape = 1;\n"
    "            float2 c = (data[0].xy + cw.xy) * f.scale;\n"
    "            p = mix(min(a,min(b,c))-1, max(a,max(b,c))+1, uv);\n"
    "            float winding = side(a,b,c);\n"
    "            out.distances = sign(winding)*float3(side(a,b,p),side(b,c,p),side(c,a,p));\n"
    "            if (winding == 0) out.ink = float4(0);\n"
    "        }\n"
    "    }\n"
    "    out.position = float4(p / f.size * float2(2,-2) + float2(-1,1),0,1);\n"
    "    return out;\n"
    "}\n"
    "fragment float4 graph_fragment(Primitive in [[stage_in]]) {\n"
    "    float3 d = in.distances;\n"
    "    if (in.shape == 0) {\n"
    "        float dist = length(float2(max(abs(d.x)-in.capsule.x,0.0f),d.y));\n"
    "        float r = in.capsule.y;\n"
    "        return in.ink * (saturate(r+0.5f-dist) - saturate(0.5f-r-dist));\n"
    "    }\n"
    "    if (in.shape == 1) return in.ink * saturate(min(d.x,min(d.y,d.z))+0.5f);\n"
    "    return in.ink;\n"
    "}\n";

@interface CCNGraphPass : NSObject {
@public
    uint64_t host;
    id<MTLRenderPipelineState> pipeline;
    id<MTLBuffer> batch;
    id<MTLCommandBuffer> rendered;
}
@end
@implementation CCNGraphPass
@end

static id<MTLRenderPipelineState> graphPipeline(id<MTLDevice> device) {
    NSError *error = nil;
    id<MTLLibrary> library = [device newLibraryWithSource:graphShader options:nil error:&error];
    if (!library) {
        NSLog(@"Graph shader compilation failed: %@", error);
        return nil;
    }
    MTLRenderPipelineDescriptor *desc = [MTLRenderPipelineDescriptor new];
    desc.vertexFunction = [library newFunctionWithName:@"graph_vertex"];
    desc.fragmentFunction = [library newFunctionWithName:@"graph_fragment"];
    MTLRenderPipelineColorAttachmentDescriptor *color = desc.colorAttachments[0];
    color.pixelFormat = MTLPixelFormatBGRA8Unorm_sRGB;
    color.blendingEnabled = YES;
    color.sourceRGBBlendFactor = color.sourceAlphaBlendFactor = MTLBlendFactorOneMinusDestinationAlpha;
    color.destinationRGBBlendFactor = color.destinationAlphaBlendFactor = MTLBlendFactorOne;
    id<MTLRenderPipelineState> result = [device newRenderPipelineStateWithDescriptor:desc error:&error];
    if (!result) NSLog(@"Graph pipeline creation failed: %@", error);
    return result;
}

static uint32_t primitiveCount(id<MTLBuffer> buffer) {
    return (uint32_t)((buffer.length / sizeof(float) - 8) / 12);
}

static void graphDraw(void *context, void *device, void *command, void *texture,
                      uint32_t w, uint32_t h, float scale) {
    (void)w;
    (void)h;
    @autoreleasepool {
        CCNGraphPass *pass = (__bridge CCNGraphPass *)context;
        id<MTLBuffer> batch;
        @synchronized (pass) {
            batch = pass->batch;
            pass->rendered = nil;
        }
        id<MTLTexture> target = (__bridge id<MTLTexture>)texture;
        id<MTLCommandBuffer> cb = (__bridge id<MTLCommandBuffer>)command;
        if (!batch || (__bridge id<MTLDevice>)device != batch.device ||
            target.pixelFormat != MTLPixelFormatBGRA8Unorm_sRGB || target.sampleCount != 1 ||
            !(scale > 0) || !isfinite(scale)) return;

        const float *rect = batch.contents;
        double x = fmax(0, floor(rect[0] * (double)scale));
        double y = fmax(0, floor(rect[1] * (double)scale));
        double right = fmin(target.width, ceil(((double)rect[0]+rect[2]) * scale));
        double bottom = fmin(target.height, ceil(((double)rect[1]+rect[3]) * scale));
        if (right <= x || bottom <= y) return;

        MTLRenderPassDescriptor *desc = [MTLRenderPassDescriptor renderPassDescriptor];
        desc.colorAttachments[0].texture = target;
        desc.colorAttachments[0].loadAction = MTLLoadActionLoad;
        desc.colorAttachments[0].storeAction = MTLStoreActionStore;
        id<MTLRenderCommandEncoder> encoder = [cb renderCommandEncoderWithDescriptor:desc];
        if (!encoder) return;
        struct { float width, height, scale; uint32_t count; } frame = {
            (float)target.width, (float)target.height, scale, primitiveCount(batch)
        };
        [encoder setRenderPipelineState:pass->pipeline];
        [encoder setScissorRect:(MTLScissorRect){(NSUInteger)x, (NSUInteger)y,
            (NSUInteger)(right-x), (NSUInteger)(bottom-y)}];
        [encoder setVertexBuffer:batch offset:0 atIndex:0];
        [encoder setVertexBytes:&frame length:sizeof(frame) atIndex:1];
        [encoder drawPrimitives:MTLPrimitiveTypeTriangleStrip vertexStart:0
                    vertexCount:4 instanceCount:frame.count + 1];
        [encoder endEncoding];
        // The SDK owns submission. Its retaining command buffer keeps this
        // immutable upload alive even if the UI publishes a new frame now.
        @synchronized (pass) {
            if (pass->batch == batch) pass->rendered = cb;
        }
    }
}

// One owner per live SDK host. Detach before closing the window.
uint64_t ccn_graph_attach(uint64_t host) {
    @autoreleasepool {
        if (!host) return 0;
        CCNGraphPass *pass = [CCNGraphPass new];
        pass->host = host;
        pass->pipeline = graphPipeline(MTLCreateSystemDefaultDevice());
        if (!pass->pipeline) return 0;
        void *owned = (__bridge_retained void *)pass;
        blood_mac_set_post_pass(host, graphDraw, owned);
        return (uint64_t)(uintptr_t)owned;
    }
}

static BOOL validBatch(const float *items, uint64_t count, NSUInteger limit) {
    if (!items || count < 8 || count > limit / sizeof(float) ||
        (count-8) % 12 || count / 4 > UINT32_MAX) return NO;
    for (uint64_t i = 0; i < count; ++i) if (!isfinite(items[i])) return NO;
    if (items[2] <= 0 || items[3] <= 0) return NO;
    for (uint64_t i = 8; i < count; i += 12) {
        if ((items[i+7] != 0 && items[i+7] != 1) || items[i+6] < 0 ||
            items[i+11] < 0 || items[i+11] > 1) return NO;
    }
    return YES;
}

uint64_t ccn_graph_upload(uint64_t handle, const float *items, uint64_t count) {
    @autoreleasepool {
        if (!handle) return 0;
        CCNGraphPass *pass = (__bridge CCNGraphPass *)(void *)(uintptr_t)handle;
        id<MTLDevice> device = pass->pipeline.device;
        id<MTLBuffer> next = nil;
        if (validBatch(items, count, device.maxBufferLength)) {
            next = [device newBufferWithBytes:items length:count * sizeof(float)
                                      options:MTLResourceStorageModeShared];
        }
        @synchronized (pass) {
            pass->batch = next;
            pass->rendered = nil;
        }
        return next != nil;
    }
}

uint64_t ccn_graph_count(uint64_t handle) {
    if (!handle) return UINT64_MAX;
    CCNGraphPass *pass = (__bridge CCNGraphPass *)(void *)(uintptr_t)handle;
    @synchronized (pass) {
        if (pass->rendered.status != MTLCommandBufferStatusCompleted) return UINT64_MAX;
        return primitiveCount(pass->batch);
    }
}

uint64_t ccn_graph_detach(uint64_t handle) {
    if (!handle) return 0;
    __weak CCNGraphPass *retiring = nil;
    {
        __attribute__((objc_precise_lifetime)) CCNGraphPass *pass =
            (__bridge_transfer CCNGraphPass *)(void *)(uintptr_t)handle;
        // The SDK serializes this setter with graphDraw under its post-pass lock.
        // Keep the context retained through unregistration, without our own lock.
        blood_mac_set_post_pass(pass->host, NULL, NULL);
        retiring = pass;
    }
    return retiring == nil;
}
