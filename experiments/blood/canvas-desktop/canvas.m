#import "../metal_post_pass.h"
#import <AppKit/AppKit.h>
#include <time.h>
#include <math.h>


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
    id<MTLTexture> tex=[device newTextureWithDescriptor:[MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm_sRGB width:w height:h mipmapped:NO]];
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
    a.pixelFormat=MTLPixelFormatBGRA8Unorm_sRGB;
    a.blendingEnabled=YES;
    a.sourceRGBBlendFactor=MTLBlendFactorSourceAlpha;
    a.destinationRGBBlendFactor=MTLBlendFactorOneMinusSourceAlpha;
    a.destinationAlphaBlendFactor=MTLBlendFactorOneMinusSourceAlpha;
    id<MTLRenderPipelineState> state=[device newRenderPipelineStateWithDescriptor:p error:&err];
    require(state!=nil,err);
    return state;
}
static id<MTLRenderPipelineState> state;
static id<MTLTexture> atlas;
static id<MTLBuffer> data;
static NSWindow *win;
static id monitor;
static float z=1,x=56,y=100;
static int selected=300,hover=300;
static BOOL focus,moving,dirty=YES,benchmark,smoke;
static double start,prepared;
static size_t instances,passes;
static int scale;
static float left(void){return benchmark?328:0;}
static float top(void){return benchmark?117:62;}

static MTLScissorRect clip(id<MTLTexture> target,float backing) {
    if(benchmark) return (MTLScissorRect){328*scale,117*scale,1272*scale,866*scale};
    return (MTLScissorRect){0,62*backing,target.width-260*backing,target.height-108*backing};
}

static void drawOverlay(id<MTLCommandBuffer> cb, id<MTLTexture> target, Viewport view) {
    if (!data) return;
    if (view.height <= 108 || view.width < 300) return;
    if (benchmark) {
        scale=(int)view.backing;
        require(target.width==1900*scale && target.height==1100*scale,@"wrong benchmark size");
    }
    MTLRenderPassDescriptor *pass=[MTLRenderPassDescriptor renderPassDescriptor];
    pass.colorAttachments[0].texture=target;
    pass.colorAttachments[0].loadAction=MTLLoadActionLoad;
    pass.colorAttachments[0].storeAction=MTLStoreActionStore;
    id<MTLRenderCommandEncoder> enc=[cb renderCommandEncoderWithDescriptor:pass];
    [enc setRenderPipelineState:state];
    [enc setScissorRect:clip(target,view.backing)];
    float viewport[]={view.width,view.height,left(),top(),selected,hover};
    [enc setVertexBytes:viewport length:sizeof viewport atIndex:1];
    [enc setVertexBuffer:data offset:0 atIndex:0];
    [enc setFragmentTexture:atlas atIndex:0];
    [enc drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:6 instanceCount:instances];
    [enc endEncoding];
    passes++;
}

static void zoom(float factor, CanvasPoint anchor) {
    float px=anchor.x, py=anchor.y;
    float next=fminf(5,fmaxf(.35,z*factor));
    x=px-(px-x)*next/z; y=py-(py-y)*next/z;
    z=next; dirty=YES; moving=NO;
}
static int hit(CanvasPoint point) {
    float px=point.x, py=point.y;
    float u=(px-x)/z,v=(py-y)/z;
    if(!NSPointInRect(NSMakePoint(u,v),NSMakeRect(0,0,640,330))) return 300;
    if(fmodf(u,32)>=30 || fmodf(v,22)>=18) return 300;
    return (int)(u/32)+20*(int)(v/22);
}
static void scroll(NSEvent *e, CanvasPoint point) {
    if(e.hasPreciseScrollingDeltas && !(e.modifierFlags & NSEventModifierFlagCommand)) {
        x+=e.scrollingDeltaX; y+=e.scrollingDeltaY; dirty=YES; moving=NO;
    } else zoom(expf(e.scrollingDeltaY*.08),point);
}
static void selectCard(NSEvent *event, CanvasPoint point) {
    selected=hit(point);
    if(selected==300) focus=NO;
}

static void handleButton(NSEvent *event, CanvasPoint point, BOOL inside) {
    static BOOL down, drag;
    static CanvasPoint origin;
    if(event.type==NSEventTypeLeftMouseDown) {
        down=inside;
        drag=NO;
        origin=point;
        return;
    }
    if(!down) return;
    if(event.type==NSEventTypeLeftMouseDragged) {
        x+=point.x-origin.x;
        y+=point.y-origin.y;
        origin=point;
        drag=YES;
        moving=NO;
        dirty=YES;
    } else if(event.type==NSEventTypeLeftMouseUp) {
        if(!drag) selectCard(event,point);
        down=NO;
        dirty=YES;
    }
}

static BOOL insideCanvas(CanvasPoint point, NSSize size) {
    if(point.x+left()>=size.width-260) return NO;
    return point.y>=0 && point.y<size.height-108;
}

static void input(NSEvent *e) {
    if(e.window!=win) return;
    NSSize size=win.contentView.bounds.size;
    CanvasPoint point={e.locationInWindow.x-left(),size.height-e.locationInWindow.y-top()};
    BOOL inside=insideCanvas(point,size);
    handleButton(e,point,inside);
    if(inside) {
        if(e.type==NSEventTypeScrollWheel) scroll(e,point);
        if(e.type==NSEventTypeMagnify) zoom(1+e.magnification,point);
    }
    int next=inside?hit(point):300;
    if(hover!=next){ hover=next; dirty=YES; }
}
uint64_t canvas_mode(void) {
    benchmark=getenv("GRAPH_BENCH")!=NULL;
    smoke=getenv("GRAPH_SMOKE")!=NULL;
    if(benchmark) puts("scale,frame,segments,arrows,cards,update_ms,ui_and_gpu_ms,complete_ms");
    return benchmark;
}
uint64_t canvas_open(uint64_t host) {
    id<MTLDevice> device=MTLCreateSystemDefaultDevice();
    require(device!=nil,@"No Metal device");
    state=pipeline(device); atlas=cards(device);
    blood_mac_set_post_pass(host,overlay,NULL);
    if(!benchmark) {
        win=(__bridge NSWindow*)blood_mac_nswindow(host);
        require(win!=nil,@"Missing native window");
        win.acceptsMouseMovedEvents=YES;
        monitor=[NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskMouseMoved|NSEventMaskLeftMouseDown|NSEventMaskLeftMouseDragged|NSEventMaskLeftMouseUp|NSEventMaskScrollWheel|NSEventMaskMagnify handler:^NSEvent*(NSEvent* e){ input(e); return e; }];
    }
    return 1;
}
static void apply(uint64_t action) {
    if(action==1){ x=56;y=100;z=1;selected=hover=300;focus=moving=NO; }
    if(action==2 || action==3) zoom(action==2?1.25:.8,(CanvasPoint){win.contentView.bounds.size.width/2-left(),win.contentView.bounds.size.height/2-top()});
    if(action==4){ focus=!focus; if(selected==300) selected=147; }
    if(action==5) moving=!moving;
}
uint64_t canvas_begin(uint64_t f,uint64_t action) {
    start=now();
    if(action) apply(action);
    if(benchmark || moving) {
        float t=benchmark?f*.2f:start*.0015;
        x=24+180*sinf(t); y=100+90*cosf(t); dirty=YES;
    }
    BOOL result=dirty||action;
    dirty=NO;
    if(benchmark) passes=0;
    return result;
}
float canvas_value(uint64_t key) {
    float values[]={z,x,y,selected,hover,focus,moving};
    return values[key];
}
void canvas_stage(const float *buf,size_t len) {
    instances=len/5;
    data=[atlas.device newBufferWithBytes:buf length:len*sizeof(float) options:MTLResourceStorageModeShared];
    require(data!=nil,@"instance allocation failed");
    prepared=now();
}
static void capture(uint64_t host) {
    uint64_t dims=blood_ui_read_pixels(host,NULL,0),w=dims>>32,h=dims&0xffffffff;
    NSBitmapImageRep *im=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:w*4 bitsPerPixel:32];
    require(w && h && blood_ui_read_pixels(host,im.bitmapData,w*h*4)==w*h*4,@"readback failed");
    for(size_t i=0;i<w*h*4;i+=4){uint8_t *p=im.bitmapData+i; uint8_t r=p[2];p[2]=p[0];p[0]=r;}
    NSString *path=[NSString stringWithFormat:@"ui%d.png",scale];
    require([[im representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:path atomically:YES],@"capture failed");
}
void canvas_finish(uint64_t host,uint64_t f) {
    double end=now();
    if(smoke && f==49) capture(host);
    if(!benchmark) return;
    require(passes==1,@"expected one GPU pass per frame");
    size_t arrows=0,cardsDrawn=0;
    const float *items=data.contents;
    for(size_t j=0;j<instances;j++){arrows+=items[5*j+4]==2; cardsDrawn+=items[5*j+4]>=3;}
    require(f!=39 || (cardsDrawn==300 && arrows==6000),@"incomplete fixture");
    printf("%d,%llu,%zu,%zu,%zu,%.6f,%.6f,%.6f\n",scale,f,instances-arrows-cardsDrawn,arrows,cardsDrawn,prepared-start,end-prepared,end-start);
    if(f==39) capture(host);
}
// Feed only our own NSWindow through AppKit's event queue during a smoke run.
static void pointer(NSEventType type,float px,float py) {
    NSPoint pos=NSMakePoint(px,win.contentView.bounds.size.height-py);
    NSEvent *e=[NSEvent mouseEventWithType:type location:pos modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:win.windowNumber context:nil eventNumber:1 clickCount:1 pressure:1];
    [NSApp postEvent:e atStart:NO];
}
static void verifySmokeState(void) {
    NSLog(@"window %.0fx%.0f passes=%zu selected=%d zoom=%.2f focus=%d x=%.1f y=%.1f instances=%zu",win.contentView.bounds.size.width,win.contentView.bounds.size.height,passes,selected,z,focus,x,y,instances);
    require(passes>1 && selected==0,@"selection failed");
    require(fabsf(x-76.25f)<.1f && fabsf(y-106.25f)<.1f,@"drag or zoom failed");
    require(focus && instances<2000,@"focus failed");
}
uint64_t canvas_smoke_done(void) {
    if(!smoke) return 0;
    static int tick;
    switch(++tick) {
        case 8: pointer(NSEventTypeMouseMoved,71,171); break;
        case 13: require(hover==0,@"hover failed"); pointer(NSEventTypeLeftMouseDown,71,171); pointer(NSEventTypeLeftMouseUp,71,171); break;
        case 20: pointer(NSEventTypeLeftMouseDown,100,200);pointer(NSEventTypeLeftMouseDragged,145,225);pointer(NSEventTypeLeftMouseUp,145,225); break;
        case 28: pointer(NSEventTypeLeftMouseDown,win.contentView.bounds.size.width-138,29);pointer(NSEventTypeLeftMouseUp,win.contentView.bounds.size.width-138,29);break;
        case 36: zoom(1.25,(CanvasPoint){200,200});break;
        case 55:
            verifySmokeState();
            return 1;
    }
    return 0;
}
