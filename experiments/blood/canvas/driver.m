#import <Metal/Metal.h>
#import <AppKit/AppKit.h>
#include <time.h>
#include <math.h>

extern uint64_t scene(float *,size_t);
extern uint64_t pan(const float *,size_t,float *,size_t,float,float);
extern int blood_last_trap_code(void);
enum { capacity=5*120000 };
static double now(void) { return clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)*1e-6; }
static void require(BOOL ok, id reason) {
    if (!ok) { NSLog(@"%@",reason); exit(1); }
}
static id<MTLTexture> cards(id<MTLDevice> device) {
    int w=3000,h=1350;
    NSBitmapImageRep *im=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:w*4 bitsPerPixel:32];
    [NSGraphicsContext saveGraphicsState];
    [NSGraphicsContext setCurrentContext:[NSGraphicsContext graphicsContextWithBitmapImageRep:im]];
    for (int i=0;i<300;i++) {
        int x=i%20*150,y=h-90-i/20*90;
        [[NSColor colorWithRed:.10 green:.18 blue:.26 alpha:1] setFill];
        NSRectFill(NSMakeRect(x,y,150,90));
        [[NSColor cyanColor] setStroke];
        NSFrameRectWithWidth(NSMakeRect(x+1,y+1,148,88),2);
        [[NSString stringWithFormat:@"Method%d",i] drawAtPoint:NSMakePoint(x+8,y+50) withAttributes:@{NSFontAttributeName:[NSFont boldSystemFontOfSize:18],NSForegroundColorAttributeName:NSColor.whiteColor}];
        [@"Benchmark fixture" drawAtPoint:NSMakePoint(x+8,y+20) withAttributes:@{NSFontAttributeName:[NSFont systemFontOfSize:13],NSForegroundColorAttributeName:NSColor.lightGrayColor}];
    }
    [NSGraphicsContext restoreGraphicsState];
    id<MTLTexture> tex=[device newTextureWithDescriptor:[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm width:w height:h mipmapped:NO]];
    [tex replaceRegion:MTLRegionMake2D(0,0,w,h) mipmapLevel:0 withBytes:im.bitmapData bytesPerRow:w*4];
    return tex;
}
static id<MTLRenderPipelineState> pipeline(id<MTLDevice> device) {
    NSError *err=nil;
    NSString *src=[NSString stringWithContentsOfFile:@"graph.metal" encoding:NSUTF8StringEncoding error:&err];
    require(src!=nil,err);
    id<MTLLibrary> lib=[device newLibraryWithSource:src options:nil error:&err];
    require(lib!=nil,err);
    MTLRenderPipelineDescriptor *p=[MTLRenderPipelineDescriptor new];
    p.vertexFunction=[lib newFunctionWithName:@"project"];
    p.fragmentFunction=[lib newFunctionWithName:@"paint"];
    MTLRenderPipelineColorAttachmentDescriptor *a=p.colorAttachments[0];
    a.pixelFormat=MTLPixelFormatRGBA8Unorm;
    a.blendingEnabled=YES;
    a.sourceRGBBlendFactor=MTLBlendFactorSourceAlpha;
    a.destinationRGBBlendFactor=MTLBlendFactorOneMinusSourceAlpha;
    a.destinationAlphaBlendFactor=MTLBlendFactorOneMinusSourceAlpha;
    id<MTLRenderPipelineState> state=[device newRenderPipelineStateWithDescriptor:p error:&err];
    require(state!=nil,err);
    return state;
}
static void save(id<MTLTexture> t,int scale) {
    NSInteger w=t.width,h=t.height;
    NSBitmapImageRep *im=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:w*4 bitsPerPixel:32];
    [t getBytes:im.bitmapData bytesPerRow:w*4 fromRegion:MTLRegionMake2D(0,0,w,h) mipmapLevel:0];
    require([[im representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:[NSString stringWithFormat:@"frame%d.png",scale] atomically:YES],@"PNG write failed");
}
int main(void) {
    @autoreleasepool {
        id<MTLDevice> device=MTLCreateSystemDefaultDevice();
        require(device!=nil,@"No Metal device");
        NSLog(@"%@",device.name);
        id<MTLCommandQueue> queue=[device newCommandQueue];
        id<MTLRenderPipelineState> state=pipeline(device);
        id<MTLTexture> atlas=cards(device);
        static float cache[capacity];
        size_t count=scene(cache,capacity);
        require(!blood_last_trap_code() && count>6300,@"Blood scene failed");
        id<MTLBuffer> data=[device newBufferWithLength:sizeof(cache) options:MTLResourceStorageModeShared];
        puts("scale,frame,segments,arrows,cards,update_ms,encode_ms,complete_ms");
        for (int scale=1;scale<=2;scale++) {
            MTLTextureDescriptor *desc=[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm width:1900*scale height:1100*scale mipmapped:NO];
            desc.usage=MTLTextureUsageRenderTarget;
            id<MTLTexture> target=[device newTextureWithDescriptor:desc];
            MTLRenderPassDescriptor *pass=[MTLRenderPassDescriptor renderPassDescriptor];
            pass.colorAttachments[0].texture=target;
            pass.colorAttachments[0].loadAction=MTLLoadActionClear;
            pass.colorAttachments[0].storeAction=MTLStoreActionStore;
            pass.colorAttachments[0].clearColor=MTLClearColorMake(.04,.07,.10,1);
            for (int f=0;f<40;f++) @autoreleasepool {
                double start=now();
                size_t n=pan(cache,count*5,data.contents,capacity,24+180*sinf(f*.2f),100+90*cosf(f*.2f));
                require(!blood_last_trap_code() && n>6300,@"Blood pan failed");
                double update=now();
                id<MTLCommandBuffer> cb=[queue commandBuffer];
                id<MTLRenderCommandEncoder> enc=[cb renderCommandEncoderWithDescriptor:pass];
                [enc setRenderPipelineState:state];
                [enc setScissorRect:(MTLScissorRect){328*scale,117*scale,1272*scale,866*scale}];
                [enc setVertexBuffer:data offset:0 atIndex:0];
                [enc setFragmentTexture:atlas atIndex:0];
                [enc drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:6 instanceCount:n];
                [enc endEncoding];
                [cb commit];
                double sent=now();
                [cb waitUntilCompleted];
                double end=now();
                require(cb.status==MTLCommandBufferStatusCompleted,cb.error);
                size_t arrows=0,cardsDrawn=0;
                const float *items=data.contents;
                for(size_t j=0;j<n;j++){ arrows+=items[5*j+4]==2; cardsDrawn+=items[5*j+4]>=3; }
                require(f!=39 || (cardsDrawn==300 && arrows==6000),@"incomplete fixture");
                printf("%d,%d,%zu,%zu,%zu,%.6f,%.6f,%.6f\n",scale,f,n-arrows-cardsDrawn,arrows,cardsDrawn,update-start,sent-update,end-start);
            }
            save(target,scale);
        }
    }
}
