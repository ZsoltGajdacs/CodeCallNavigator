#import <Foundation/Foundation.h>

// Only CLI envelopes cross the graph boundary. Dot receives numeric indices only.
static NSError *issue(NSString *text) {
    return [NSError errorWithDomain:@"BloodGraph" code:1 userInfo:@{NSLocalizedDescriptionKey:text}];
}
static NSTask *running;
static BOOL closing;
void cancelQueries(void) {
    @synchronized(NSTask.class) {
        closing=YES;
        if(running.running) [running terminate];
    }
}
static BOOL hasQueryError(NSDictionary *response) {
    return [response[@"error"] isKindOfClass:NSDictionary.class];
}
static BOOL validOutput(id json, int exitStatus) {
    if (![json isKindOfClass:NSDictionary.class]) return NO;
    return exitStatus == 0 || hasQueryError(json);
}
static BOOL validEnvelope(NSDictionary *response, NSString *generation) {
    if (![response[@"version"] isEqual:@2]) return NO;
    if (![response[@"result"] isKindOfClass:NSDictionary.class]) return NO;
    if (![response[@"generation"] isKindOfClass:NSString.class]) return NO;
    return !generation || [generation isEqual:response[@"generation"]];
}
static void sendInput(NSTask *task, NSPipe *in, NSData *input) {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW,60*NSEC_PER_SEC),dispatch_get_global_queue(0,0),^{
        if(task.running) [task terminate];
    });
    dispatch_async(dispatch_get_global_queue(0,0),^{
        [in.fileHandleForWriting writeData:input error:NULL];
        [in.fileHandleForWriting closeFile];
    });
}
static NSDictionary *invoke(NSString *binary, NSArray *args, NSData *input, NSError **err) {
    NSTask *task=[NSTask new];
    task.executableURL=[NSURL fileURLWithPath:binary];
    task.arguments=args;
    NSPipe *out=[NSPipe pipe],*in=[NSPipe pipe];
    task.standardInput=in;task.standardOutput=out;task.standardError=NSFileHandle.fileHandleWithNullDevice;
    @synchronized(NSTask.class) {
        if(closing || ![task launchAndReturnError:err])return nil;
        running=task;
    }
    sendInput(task,in,input);
    NSData *bytes=[out.fileHandleForReading readDataToEndOfFile];
    [task waitUntilExit];
    @synchronized(NSTask.class){running=nil;}
    id json=[NSJSONSerialization JSONObjectWithData:bytes options:0 error:err];
    if(!validOutput(json, task.terminationStatus)) {
        *err=issue([NSString stringWithFormat:@"%@ failed. Check installation and saved analysis.",binary.lastPathComponent]);return nil;
    }
    return json;
}
static NSData *queryData(NSDictionary *context, NSDictionary *query, NSError **err) {
    NSMutableDictionary *req=[@{@"version":@2,@"project":context[@"project"],@"query":query} mutableCopy];
    if(context[@"generation"]) req[@"expected_generation"]=context[@"generation"];
    return [NSJSONSerialization dataWithJSONObject:req options:0 error:err];
}
static NSDictionary *request(NSDictionary *context,NSDictionary *query,NSError **err) {
    NSString *cli=NSProcessInfo.processInfo.environment[@"CCNAVIGATOR"] ?: [NSHomeDirectory() stringByAppendingPathComponent:@".local/bin/ccnavigator"];
    NSDictionary *response=invoke(cli,@[@"query"],queryData(context,query,err),err);
    if(!response) return nil;
    if(hasQueryError(response)){
        *err=issue(response[@"error"][@"message"] ?: @"Query failed");return nil;
    }
    if(!validEnvelope(response, context[@"generation"])) {
        *err=issue(@"Graph changed or incompatible CLI. Reopen the project.");return nil;
    }
    return response;
}
static NSData *dotInput(NSArray *nodes, NSArray *edges) {
    NSMutableString *dot=[@"digraph G { graph [rankdir=LR,nodesep=0.36,ranksep=1.05,pack=24]; node [shape=box,width=3.0,height=1.0,fixedsize=true];" mutableCopy];
    for(int i=0;i<nodes.count;i++) [dot appendFormat:@"n%d;",i];
    for(NSDictionary *e in edges) [dot appendFormat:@"n%@ -> n%@;",e[@"a"],e[@"b"]];
    [dot appendString:@"}"];
    return [dot dataUsingEncoding:NSUTF8StringEncoding];
}
static NSArray *point(NSDictionary *obj, NSUInteger index, float height) {
    NSArray *p=[obj[@"pos"] componentsSeparatedByString:@","];
    if(p.count!=2) return nil;
    if(![obj[@"name"] isEqual:[NSString stringWithFormat:@"n%lu",index]]) return nil;
    return @[@([p[0] floatValue]-108),@(height-[p[1] floatValue]-36)];
}
static NSDictionary *positions(NSDictionary *d, NSUInteger count, NSError **err) {
    NSArray *bounds=[d[@"bb"] componentsSeparatedByString:@","];
    if(bounds.count!=4 || [d[@"objects"] count]!=count){ *err=issue(@"Incomplete layout");return nil; }
    NSMutableArray *points=[NSMutableArray array];
    for(NSDictionary *obj in d[@"objects"]){
        NSArray *position=point(obj,points.count,[bounds[3] floatValue]);
        if(!position){*err=issue(@"Invalid layout");return nil;}
        [points addObject:position];
    }
    return @{@"positions":points,@"width":bounds[2],@"height":bounds[3]};
}
static NSDictionary *layout(NSArray *nodes, NSArray *edges,NSError **err) {
    if(!nodes.count) return @{@"positions":@[],@"width":@1,@"height":@1};
    NSString *bin=NSProcessInfo.processInfo.environment[@"GRAPHVIZ_DOT"] ?: @"/opt/homebrew/bin/dot";
    NSDictionary *d=invoke(bin,@[@"-Tjson0"],dotInput(nodes,edges),err);
    return d ? positions(d,nodes.count,err) : nil;
}
static BOOL collectNodes(NSArray *pageNodes,NSMutableArray *nodes,NSMutableDictionary *ids,NSError **err){
    for(NSDictionary *n in pageNodes){
        if(![n[@"id"] isKindOfClass:NSString.class] || ![n[@"label"] isKindOfClass:NSString.class]){*err=issue(@"Invalid symbol");return NO;}
        if(!ids[n[@"id"]]){ ids[n[@"id"]]=@(nodes.count);[nodes addObject:n]; }
    }
    return YES;
}
@interface GraphPages : NSObject
@property(nonatomic, strong) NSMutableArray *nodes;
@property(nonatomic, strong) NSMutableArray *edges;
@property(nonatomic, strong) NSMutableDictionary *ids;
@end
@implementation GraphPages
- (instancetype)init {
    if ((self = [super init])) {
        _nodes = [NSMutableArray array];
        _edges = [NSMutableArray array];
        _ids = [NSMutableDictionary dictionary];
    }
    return self;
}
@end

static BOOL collectEdges(NSDictionary *page, GraphPages *pages, NSUInteger before, NSError **err) {
    NSDictionary *ids=pages.ids;
    for(NSDictionary *e in page[@"edges"]){
        NSNumber *a=ids[e[@"from"]], *b=ids[e[@"to"]];
        if(!a || !b){*err=issue(@"Dangling relationship");return NO;}
        // Both directed selections include the induced edges on their intersection.
        if(a.unsignedIntegerValue<before && b.unsignedIntegerValue<before) continue;
        [pages.edges addObject:@{@"a":a,@"b":b,@"fact":e}];
    }
    return YES;
}
static BOOL mergePage(NSDictionary *page, GraphPages *pages, NSError **err) {
    if(![page[@"nodes"] isKindOfClass:NSArray.class] || ![page[@"edges"] isKindOfClass:NSArray.class]){
        *err=issue(@"Missing graph data");
        return NO;
    }
    NSUInteger before=pages.nodes.count;
    if(!collectNodes(page[@"nodes"], pages.nodes, pages.ids, err))return NO;
    return collectEdges(page, pages, before, err);
}
static NSDictionary *selection(NSDictionary *spec, NSString *dir) {
    NSDictionary *sel=spec[@"symbol"]?@{@"kind":@"neighborhood",@"symbols":@[spec[@"symbol"]],@"depth":spec[@"depth"]?:@1,@"direction":dir}:@{@"kind":@"overview"};
    return @{@"kind":@"selection",@"selection":sel,@"limits":@{@"nodes":spec[@"symbol"]?@150:@300,@"edges":@3000}};
}
static NSDictionary *displayGraph(GraphPages *pages, NSDictionary *ctx, BOOL clipped, NSError **err) {
    if(pages.nodes.count>300 || pages.edges.count>6000){*err=issue(@"Selection exceeded display limits");return nil;}
    NSDictionary *coords=layout(pages.nodes,pages.edges,err);
    if(!coords)return nil;
    NSNumber *root=pages.ids[ctx[@"symbol"]?:@""]?:@300;
    return @{@"nodes":pages.nodes,@"edges":pages.edges,@"ctx":ctx,@"layout":coords,@"truncated":@(clipped),@"root":root};
}
static NSDictionary *methodSearch(NSDictionary *spec) {
    return @{@"kind":@"search",@"text":spec[@"search"],@"category":@"methods",@"limit":@50,@"offset":spec[@"offset"]?:@0};
}
static void adoptGeneration(NSMutableDictionary *ctx, NSDictionary *response) {
    ctx[@"generation"]=response[@"generation"];
    ctx[@"freshness"]=response[@"freshness"][@"input_status"]?:@"unknown";
}
NSDictionary *fetchGraph(NSDictionary *spec,NSError **err){
    if(spec[@"search"]){
        NSDictionary *r=request(spec,methodSearch(spec),err);
        return r[@"result"];
    }
    NSMutableDictionary *ctx=[spec mutableCopy];
    GraphPages *pages=[GraphPages new];
    BOOL clipped=NO;
    NSArray *directions=spec[@"symbol"]?@[@"Outgoing",@"Incoming"]:@[@"overview"];
    for(NSString *dir in directions){
        NSDictionary *r=request(ctx,selection(spec,dir),err);
        if(!r)return nil;
        adoptGeneration(ctx,r);
        if(!mergePage(r[@"result"],pages,err))return nil;
        clipped|=[r[@"result"][@"truncated"] boolValue];
    }
    return displayGraph(pages,ctx,clipped,err);
}
