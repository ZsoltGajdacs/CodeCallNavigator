#import "bridge.h"
#import "../metal_post_pass.h"
#import <AppKit/AppKit.h>
#include <time.h>
#include <sys/resource.h>
#include <math.h>


double now(void) { return clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)*1e-6; }
static void require(BOOL ok, id reason) {
    if (!ok) { NSLog(@"%@",reason); exit(1); }
}
static id<MTLTexture> cards(id<MTLDevice> device) {
    int w=15*320,h=MAX(1,([graph[@"nodes"] count]+14)/15)*106;
    NSBitmapImageRep *im=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:w*4 bitsPerPixel:32];
    [NSGraphicsContext saveGraphicsState];
    [NSGraphicsContext setCurrentContext:[NSGraphicsContext graphicsContextWithBitmapImageRep:im]];
    for (int i=0;i<[graph[@"nodes"] count];i++) {
        int x=i%15*320,y=h-106-i/15*106;
        NSDictionary *n=graph[@"nodes"][i];
        [[NSColor colorWithRed:.10 green:.18 blue:.26 alpha:1] setFill];
        NSRectFill(NSMakeRect(x,y,320,106));
        [[NSColor cyanColor] setStroke];
        NSFrameRectWithWidth(NSMakeRect(x+1,y+1,318,104),2);
        [n[@"label"] drawInRect:NSMakeRect(x+12,y+54,296,36) withAttributes:@{NSFontAttributeName:[NSFont boldSystemFontOfSize:24],NSForegroundColorAttributeName:NSColor.whiteColor}];
        [(n[@"container"]?:@"") drawInRect:NSMakeRect(x+12,y+12,296,31) withAttributes:@{NSFontAttributeName:[NSFont systemFontOfSize:19],NSForegroundColorAttributeName:NSColor.lightGrayColor}];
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
NSWindow *win;
static id monitor;
static float z=1,x=56,y=100;
int selected=300,hover=300;
BOOL focus,profiling,smoke;
int dirty=3;
static double elapsed,opened;
static unsigned width,height;
static double start;
static size_t instances,passes;

static float left(void){return 0;}
static float top(void){return 62;}

static MTLScissorRect clip(id<MTLTexture> target,float backing) {

    return (MTLScissorRect){0,62*backing,target.width-300*backing,target.height-108*backing};
}

static void drawOverlay(id<MTLCommandBuffer> cb, id<MTLTexture> target, Viewport view) {
    if (!data) return;
    if (view.height <= 108 || view.width <= 300) return;
    width=(unsigned)target.width;
    height=(unsigned)target.height;
    MTLRenderPassDescriptor *pass=[MTLRenderPassDescriptor renderPassDescriptor];
    pass.colorAttachments[0].texture=target;
    pass.colorAttachments[0].loadAction=MTLLoadActionLoad;
    pass.colorAttachments[0].storeAction=MTLStoreActionStore;
    id<MTLRenderCommandEncoder> enc=[cb renderCommandEncoderWithDescriptor:pass];
    [enc setRenderPipelineState:state];
    [enc setScissorRect:clip(target,view.backing)];
    float viewport[]={view.width,view.height,left(),top(),selected,hover,atlas.height/106};
    [enc setVertexBytes:viewport length:sizeof viewport atIndex:1];
    [enc setVertexBuffer:data offset:0 atIndex:0];
    [enc setFragmentTexture:atlas atIndex:0];
    [enc drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:6 instanceCount:instances];
    [enc endEncoding];
    passes++;
}

static void zoom(float factor, CanvasPoint anchor) {
    float px=anchor.x, py=anchor.y;
    float next=fminf(3,fmaxf(.004,z*factor));
    x=px-(px-x)*next/z; y=py-(py-y)*next/z;
    z=next; dirty=MAX(dirty,2);
}
static int hit(CanvasPoint point) {
    float px=point.x, py=point.y;
    float u=(px-x)/z,v=(py-y)/z;
    int i=0;
    for(NSArray *pos in graph[@"layout"][@"positions"]){
        float dx=u-[pos[0] floatValue],dy=v-[pos[1] floatValue];
        if(NSPointInRect(NSMakePoint(dx,dy),NSMakeRect(0,0,216,72)))return i;
        i++;
    }
    return 300;
}
static void scroll(NSEvent *e, CanvasPoint point) {
    if(e.hasPreciseScrollingDeltas && !(e.modifierFlags & NSEventModifierFlagCommand)) {
        x+=e.scrollingDeltaX; y+=e.scrollingDeltaY; dirty=MAX(dirty,2);
    } else zoom(expf(e.scrollingDeltaY*.08),point);
}
static void selectCard(NSEvent *event, CanvasPoint point) {
    selected=hit(point);
    if(selected==300) focus=NO;
    if(event.clickCount==2 && selected<300) navigate(11);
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
        dirty=MAX(dirty,2);
    } else if(event.type==NSEventTypeLeftMouseUp) {
        if(!drag) selectCard(event,point);
        down=NO;
        dirty=MAX(dirty,2);
    }
}

static BOOL insideCanvas(CanvasPoint point, NSSize size) {
    if(point.x+left()>=size.width-300) return NO;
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
    if(hover!=next){ hover=next; dirty=MAX(dirty,2); }
}
uint64_t canvas_open(uint64_t host) {
    id<MTLDevice> device=MTLCreateSystemDefaultDevice();
    require(device!=nil,@"No Metal device");
    signal(SIGPIPE,SIG_IGN);
    state=pipeline(device);opened=now();
    profiling=getenv("GRAPH_PROFILE")!=NULL;smoke=getenv("GRAPH_SMOKE")!=NULL;
    blood_mac_set_post_pass(host,overlay,NULL);
    {
        win=(__bridge NSWindow*)blood_mac_nswindow(host);
        require(win!=nil,@"Missing native window");
        win.acceptsMouseMovedEvents=YES;
        monitor=[NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskMouseMoved|NSEventMaskLeftMouseDown|NSEventMaskLeftMouseDragged|NSEventMaskLeftMouseUp|NSEventMaskScrollWheel|NSEventMaskMagnify handler:^NSEvent*(NSEvent* e){ input(e); return e; }];
    }
    startProject();
    return 1;
}
extern uint64_t canvas_text(uint64_t,uint8_t*,size_t);
void cancelQueries(void);
void canvas_close(void){
    [NSEvent removeMonitor:monitor];
    cancelQueries();
}
void fit(void) {
    float w=win.contentView.bounds.size.width-300,h=win.contentView.bounds.size.height-108;
    float gw=[graph[@"layout"][@"width"] floatValue],gh=[graph[@"layout"][@"height"] floatValue];
    z=fminf(1.25,fminf((w-48)/fmaxf(gw,1),(h-48)/fmaxf(gh,1)));
    x=(w-z*gw)/2;y=(h-z*gh)/2;
    if(profiling){x=24;y=100;z=.2;}
}
static void action(uint64_t code) {
    if(code==1)fit();
    else if(code==2||code==3)zoom(code==2?1.25:.8,(CanvasPoint){(win.contentView.bounds.size.width-300)/2,(win.contentView.bounds.size.height-108)/2});
    else if(code==4 && [graph[@"nodes"] count]){if(selected==300)selected=0;focus=!focus;}
    else navigate(code);
    dirty=MAX(2,dirty);
}
static void motion(void) {
    elapsed=now()-ready-1500;
    if(elapsed<0||elapsed>=30000)return;
    int drag=(int)(elapsed/10000);
    float t=fmod(elapsed,10000)/2500;
    float amount=t<=1?t:(t<=3?2-t:t-4);
    x=24+(drag==2?-180:180)*amount;
    y=100+(drag?90:0)*amount;
    dirty=MAX(1,dirty);
}
uint64_t canvas_begin(uint64_t code) {
    start=now();
    if(code) action(code);
    if(profiling && ready)motion();
    if(dirty==3 && graph)atlas=cards(state.device);
    if(dirty>=2)rebuildPanel();
    int result=dirty;dirty=0;
    return result;
}
float canvas_value(uint64_t key) {
    float values[]={z,x,y,selected,hover,focus,canvas_text(UINT64_MAX,NULL,0),profiling && ready,[graph[@"nodes"] count],[graph[@"edges"] count]};
    return values[key];
}
void canvas_graph(float *coords,size_t cap,float *edges,size_t limit){
    size_t i=0;
    for(NSArray *p in graph[@"layout"][@"positions"]){
        require(i+2<=cap,@"node limit exceeded");
        coords[i++]=[p[0] floatValue];coords[i++]=[p[1] floatValue];
    }
    i=0;
    for(NSDictionary *e in graph[@"edges"]){
        require(i+3<=limit,@"relationship limit exceeded");
        NSDictionary *r=e[@"fact"];
        edges[i++]=[e[@"a"] floatValue];edges[i++]=[e[@"b"] floatValue];
        edges[i++]=!([r[@"certainty"] isEqual:@"direct"] && [r[@"kind"] isEqual:@"call"]);
    }
}
void canvas_stage(const float *buf,size_t len) {
    instances=len/5;
    data=len?[atlas.device newBufferWithBytes:buf length:len*sizeof(float) options:MTLResourceStorageModeShared]:nil;
    require(!len||data!=nil,@"instance allocation failed");
}
static void capture(uint64_t host) {
    uint64_t dims=blood_ui_read_pixels(host,NULL,0),w=dims>>32,h=dims&0xffffffff;
    NSBitmapImageRep *im=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:w*4 bitsPerPixel:32];
    require(w && h && blood_ui_read_pixels(host,im.bitmapData,w*h*4)==w*h*4,@"readback failed");
    for(size_t i=0;i<w*h*4;i+=4){uint8_t *p=im.bitmapData+i; uint8_t r=p[2];p[2]=p[0];p[0]=r;}
    NSString *path=NSProcessInfo.processInfo.environment[@"GRAPH_CAPTURE"];
    if(!path)return;
    require([[im representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:path atomically:YES],@"capture failed");
}
static int exercise(int phase,uint64_t host){

    switch(phase){
    case 1:
        require(passes && instances,@"empty scene");
        capture(host);exerciseSearch();return 2;
    case 2:
        require(searchReady(),@"method search failed");
        action(100);return 3;
    case 3:
        require(selected<300,@"method focus missing");
        action(13);return 4;
    case 4:
        require([graph[@"ctx"][@"depth"] intValue]==3,@"depth failed");
        action(8);return 5;
    case 5:
        action(8);return 6;
    default:
        fprintf(stderr,"navigation returned %lu nodes\n",[graph[@"nodes"] count]);return 7;
    }
}
static uint64_t finishProfileFrame(void) {
    if(elapsed>=30000)return 1;
    if(elapsed>=0)printf("%.5f,%u,%u,%.6f,%.6f,%zu\n",elapsed,width,height,start,now()-start,passes);
    return 0;
}

static BOOL measurementReady(void) {
    if(!smoke && !profiling) return NO;
    if(now()-opened>90000) exit(8);
    return ready && !busy;
}

uint64_t canvas_finish(uint64_t host){
    static int phase;
    if(!measurementReady()) return 0;
    if(!phase){
        struct rusage usage;
        getrusage(RUSAGE_CHILDREN,&usage);
        fprintf(stderr,"first graph %.2f ms, child maxrss %ld bytes\n",now()-opened,usage.ru_maxrss);
        phase++;
    }
    if(smoke){
        if(now()-ready>=450) phase=exercise(phase,host);
        return phase==7;
    }
    return finishProfileFrame();
}
