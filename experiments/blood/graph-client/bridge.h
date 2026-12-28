#import <AppKit/AppKit.h>
NSDictionary *fetchGraph(NSDictionary *spec,NSError **err);
extern NSDictionary *graph;
extern NSWindow *win;
extern int selected,hover;
extern BOOL focus,profiling,smoke,busy;
extern int dirty;
extern double ready;
double now(void);
void fit(void);
void navigate(uint64_t action);
void load(NSDictionary *spec,BOOL push);
void rebuildPanel(void);
void startProject(void);
void exerciseSearch(void);
BOOL searchReady(void);
