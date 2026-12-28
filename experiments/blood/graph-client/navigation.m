#import "bridge.h"
NSDictionary *graph;
static NSMutableArray *history;
static NSArray *items,*lines;
static NSDictionary *results,*searchSpec;
static NSString *notice;
BOOL busy;
double ready;
static NSString *shorten(NSString *s,NSUInteger limit){
    if(!s)return @"";
    if(s.length<=limit)return s;
    return [[s substringToIndex:[s rangeOfComposedCharacterSequenceAtIndex:limit].location] stringByAppendingString:@"…"];
}
static NSDictionary *context(NSString *symbol,int depth){
    NSMutableDictionary *spec=[graph[@"ctx"] mutableCopy];
    [spec removeObjectForKey:@"symbol"];
    if(symbol) spec[@"symbol"]=symbol;
    spec[@"depth"]=@(depth);
    return spec;
}
static void updateHistory(BOOL push) {
    if(graph && push){
        if(history.count==40) [history removeObjectAtIndex:0];
        [history addObject:graph[@"ctx"]];
    }
    if(!push && history.count) [history removeLastObject];
}
static void install(NSDictionary *result,BOOL push){
    if(result[@"hits"]){results=result;return;}
    updateHistory(push);
    graph=result;results=nil;
    selected=[graph[@"root"] intValue];hover=300;focus=NO;
    fit();dirty=3;ready=now();
    if(profiling || smoke) fprintf(stderr,"loaded %lu %lu\n",[graph[@"nodes"] count],[graph[@"edges"] count]);
}
void load(NSDictionary *spec,BOOL push){
    if(busy || !spec)return;
    busy=YES;notice=@"Reading saved analysis…";dirty=MAX(dirty,2);
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{
        NSError *err=nil;
        NSDictionary *result=fetchGraph(spec,&err);
        dispatch_async(dispatch_get_main_queue(),^{
            busy=NO;notice=nil;
            if(result)install(result,push);
            else {
                notice=err.localizedDescription?:@"Cannot read graph";
                if(profiling || smoke){NSLog(@"%@",notice);exit(4);}
            }
            dirty=MAX(2,dirty);
        });
    });
}
static void chooseProject(void){
    NSOpenPanel *p=NSOpenPanel.openPanel;
    p.canChooseDirectories=YES;p.canChooseFiles=NO;
    p.message=@"Choose a project with an existing ccnavigator analysis";
    if([p runModal]==NSModalResponseOK)load(@{@"project":p.URL.path},YES);
}
void startProject(void){
    history=[NSMutableArray array];
    NSDictionary *env=NSProcessInfo.processInfo.environment;
    if(env[@"GRAPH_PROFILE"]){
        NSDictionary *spec=[NSJSONSerialization JSONObjectWithData:[NSData dataWithContentsOfFile:env[@"GRAPH_PROFILE"]] options:0 error:NULL];
        if(!spec)exit(5);
        load(@{@"project":spec[@"project"],@"generation":spec[@"generation"],@"symbol":spec[@"symbol"],@"depth":@3},YES);
    }else if(env[@"GRAPH_PROJECT"])load(@{@"project":env[@"GRAPH_PROJECT"]},YES);
}
static void findMethods(NSString *text){
    searchSpec=@{@"project":graph[@"ctx"][@"project"],@"generation":graph[@"ctx"][@"generation"],@"search":text};
    load(searchSpec,NO);
}
static void search(void){
    NSAlert *prompt=[NSAlert new];
    prompt.messageText=@"Find a method in the saved graph";
    NSTextField *field=[[NSTextField alloc] initWithFrame:NSMakeRect(0,0,390,28)];
    prompt.accessoryView=field;prompt.window.initialFirstResponder=field;
    [prompt addButtonWithTitle:@"Search"];[prompt addButtonWithTitle:@"Cancel"];
    if([prompt runModal]!=NSAlertFirstButtonReturn || !field.stringValue.length)return;
    findMethods(field.stringValue);
}
static BOOL touchesSelected(NSDictionary *edge) {
    return [edge[@"a"] intValue]==selected || [edge[@"b"] intValue]==selected;
}
static NSString *relationshipText(NSDictionary *edge) {
    NSString *from=graph[@"nodes"][[edge[@"a"] intValue]][@"label"];
    NSString *to=graph[@"nodes"][[edge[@"b"] intValue]][@"label"];
    NSDictionary *r=edge[@"fact"];
    return [NSString stringWithFormat:@"\n%@ → %@ · %@ / %@ · %@ ×%@\n%@",from,to,r[@"kind"],r[@"classification"][@"resolution"],r[@"certainty"],r[@"count"],r[@"provenance"]?:@""];
}
static NSString *nodeDetails(NSDictionary *n) {
    NSMutableString *s=[NSMutableString stringWithFormat:@"%@\n%@:%@\n",n[@"signature"],n[@"file"],n[@"line"]];
    for(NSDictionary *edge in graph[@"edges"]){
        if(touchesSelected(edge)) [s appendString:relationshipText(edge)];
    }
    return shorten(s,1450);
}
static void details(void){
    NSAlert *a=[NSAlert new];
    a.messageText=@"Saved graph";
    a.informativeText=notice?:@"Choose a folder with a saved CLI graph. Use ccnavigator analyze first if necessary.";
    if(selected<300 && !notice){
        NSDictionary *n=graph[@"nodes"][selected];
        a.messageText=n[@"label"];
        a.informativeText=nodeDetails(n);
    }
    [a runModal];
}
static void follow(NSDictionary *row){
    if(!row[@"offset"]){load(context(row[@"id"],1),YES);return;}
    NSMutableDictionary *page=[searchSpec mutableCopy];
    page[@"offset"]=row[@"offset"];
    load(page,NO);
}
static void goBack(void) {
    if(results){results=nil;notice=nil;}
    else if(history.count)load(history.lastObject,NO);
}
static void expandSelected(int depth) {
    if(selected==300){notice=@"Select a method or use Find method first.";return;}
    load(context(graph[@"nodes"][selected][@"id"],depth),YES);
}
static void graphAction(uint64_t code) {
    if(code==7)search();
    if(code==8)goBack();
    if(code==9)load(context(nil,1),YES);
    if(code>=11 && code<=13)expandSelected((int)code-10);
    if(code>=100 && code-100<items.count) follow(items[code-100]);
}
void navigate(uint64_t code){
    if(busy)return;
    if(code==6){chooseProject();return;}
    if(code==14){details();return;}
    if(!graph){chooseProject();return;}
    graphAction(code);
}
void exerciseSearch(void){
    findMethods(graph[@"nodes"][0][@"label"]);
}
BOOL searchReady(void){return results && items.count>0;}
static NSDictionary *neighborRow(NSDictionary *edge) {
    BOOL outgoing=[edge[@"a"] intValue]==selected;
    int index=[edge[outgoing?@"b":@"a"] intValue];
    NSDictionary *n=graph[@"nodes"][index];
    NSString *label=[NSString stringWithFormat:@"%@ %@ · %@",outgoing?@"→":@"←",shorten(n[@"label"],19),edge[@"fact"][@"certainty"]];
    return @{@"label":label,@"id":n[@"id"]};
}
static NSArray *neighbors(void){
    NSMutableArray *rows=[NSMutableArray array];
    if(selected==300)return rows;
    for(NSDictionary *e in graph[@"edges"]){
        if(!touchesSelected(e)) continue;
        [rows addObject:neighborRow(e)];
        if(rows.count==80)break;
    }
    return rows;
}
static NSArray *hits(void){
    NSMutableArray *rows=[NSMutableArray array];
    int offset=[results[@"offset"] intValue];
    if(offset>0)[rows addObject:@{@"label":@"Previous results",@"offset":@(offset-50)}];
    for(NSDictionary *h in results[@"hits"]){
        NSString *name=[NSString stringWithFormat:@"%@ · %@",shorten(h[@"name"],18),shorten([[h[@"detail"] componentsSeparatedByString:@"::"] count]>1?[h[@"detail"] componentsSeparatedByString:@"::"][1]:h[@"detail"],15)];
        [rows addObject:@{@"id":h[@"target"][@"symbol"],@"label":name}];
    }
    if([results[@"more"] boolValue])[rows addObject:@{@"label":@"More results",@"offset":@(offset+50)}];
    return rows;
}
static NSString *graphSummary(NSDictionary *ctx) {
    if(!graph) return @"Saved analysis";
    NSString *scope=ctx[@"symbol"]?[NSString stringWithFormat:@"%@ hop",ctx[@"depth"]]:@"overview";
    return [NSString stringWithFormat:@"%@  ·  %@  ·  %@",[ctx[@"freshness"] uppercaseString],shorten(ctx[@"generation"],8),scope];
}
static NSString *graphStatus(void) {
    if(!graph) return @"Open an analyzed project, then search for a method or double-click a card.";
    return [NSString stringWithFormat:@"%lu methods    %lu relationships%@   /   Drag to pan   ·   Wheel to zoom   ·   Double-click to explore   ·   Dashed = non-direct or reference",[graph[@"nodes"] count],[graph[@"edges"] count],[graph[@"truncated"] boolValue]?@"   ·   PARTIAL":@""];
}
static NSString *panelHint(void) {
    if(!results) return @"← Incoming / Outgoing →   ·   Up to 80";
    return items.count?@"Open a result   ·   Back to dismiss":@"No results";
}
static NSString *panelSubtitle(NSDictionary *n) {
    if(results) return shorten(searchSpec[@"search"],32);
    if(!n) return @"Click a method to inspect";
    return [NSString stringWithFormat:@"%@ : %@",shorten([n[@"file"] lastPathComponent],26),n[@"line"]];
}
static NSDictionary *inspectedNode(void) {
    int idx=selected<300?selected:hover;
    return idx<300?graph[@"nodes"][idx]:nil;
}
void rebuildPanel(void){
    NSDictionary *ctx=graph[@"ctx"];
    NSDictionary *n=inspectedNode();
    items=results?hits():neighbors();
    NSMutableArray *rows=[@[
        shorten([ctx[@"project"] lastPathComponent]?:@"No project",26),graphSummary(ctx),
        results?@"Search results":shorten(n[@"label"]?:@"Select a card",24),
        panelSubtitle(n), focus?@"All edges":@"Focus edges",
        panelHint(),shorten(notice?:graphStatus(),150)] mutableCopy];
    for(NSDictionary *item in items)[rows addObject:shorten(item[@"label"],34)];
    lines=rows;
}
uint64_t canvas_text(uint64_t key,uint8_t *dst,size_t cap){
    if(key==UINT64_MAX)return lines.count;
    NSData *s=[lines[key] dataUsingEncoding:NSUTF8StringEncoding];
    if(s.length>cap)return 0;
    memcpy(dst,s.bytes,s.length);return s.length;
}
