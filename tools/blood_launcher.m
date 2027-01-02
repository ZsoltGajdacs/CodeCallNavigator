// Launch the existing desktop with absolute paths so Finder and Terminal
// use the same bundled tools and a separate Blood session database.
#import <Foundation/Foundation.h>
#include <unistd.h>

int main(void) {
    @autoreleasepool {
        NSBundle *bundle = NSBundle.mainBundle;
        NSString *resources = bundle.resourcePath;
        NSString *bin = bundle.executablePath.stringByDeletingLastPathComponent;
        NSString *graphviz = [resources stringByAppendingPathComponent:@"analyzers/graphviz"];
        NSString *runtime = [resources stringByAppendingPathComponent:@"Runtime"];
        NSString *path = [NSString stringWithFormat:@"%@/bin:%@:%s", graphviz, runtime,
                          getenv("PATH") ?: "/usr/bin:/bin"];
        NSString *plugins = [graphviz stringByAppendingPathComponent:@"lib/graphviz"];
        NSString *home = NSProcessInfo.processInfo.environment[@"HOME"];
        if (!resources || !bin || !home.isAbsolutePath) return 2;
        NSString *support = [home stringByAppendingPathComponent:@"Library/Application Support/CodeCallNavigatorBlood"];
        NSString *graphs = [support stringByAppendingPathComponent:@"graphs/v1"];
        if (![NSFileManager.defaultManager createDirectoryAtPath:support
                withIntermediateDirectories:YES attributes:nil error:nil]) return 3;
        if (setenv("CODECALLNAVIGATOR_GRAPH_LIBRARY", graphs.fileSystemRepresentation, 1) ||
            setenv("PATH", path.fileSystemRepresentation, 1) ||
            setenv("GVBINDIR", plugins.fileSystemRepresentation, 1)) return 4;
        const char *ui = [bin stringByAppendingPathComponent:@"CodeCallNavigator"].fileSystemRepresentation;
        execl(ui, ui, [bin stringByAppendingPathComponent:@"ccnavigator"].fileSystemRepresentation,
              [support stringByAppendingPathComponent:@"ccn-blood-v1.sqlite3"].fileSystemRepresentation,
              [resources stringByAppendingPathComponent:@"Fonts"].fileSystemRepresentation, NULL);
        perror("Launch CodeCallNavigator Blood");
        return 5;
    }
}
