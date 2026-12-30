#import <AppKit/AppKit.h>

// Test-only. Change this process's effective appearance without changing
// system preferences or sending events to another process.
uint64_t ccn_probe_appearance(uint64_t dark) {
    NSApp.appearance = [NSAppearance appearanceNamed:dark ? NSAppearanceNameDarkAqua : NSAppearanceNameAqua];
    return NSApp.appearance != nil;
}

static void collectNames(id item, NSMutableSet<NSString *> *names, NSUInteger depth) {
    if (!item || depth > 24) return;
    if ([item respondsToSelector:@selector(accessibilityTitle)]) {
        NSString *title = [item accessibilityTitle];
        if (title.length) [names addObject:title];
    }
    if ([item respondsToSelector:@selector(accessibilityLabel)]) {
        NSString *label = [item accessibilityLabel];
        if (label.length) [names addObject:label];
    }
    if ([item respondsToSelector:@selector(accessibilityChildren)]) {
        for (id child in [item accessibilityChildren]) collectNames(child, names, depth + 1);
    }
}

static void visitViews(NSView *view, NSMutableSet<NSString *> *names) {
    collectNames(view, names, 0);
    for (NSView *child in view.subviews) visitViews(child, names);
}

uint64_t ccn_probe_controls(uint64_t dark) {
    @autoreleasepool {
        for (NSWindow *window in NSApp.windows) {
            if (![window.title isEqualToString:@"Control verification"]) continue;
            NSAppearanceName applied = [window.effectiveAppearance bestMatchFromAppearancesWithNames:
                @[NSAppearanceNameAqua, NSAppearanceNameDarkAqua]];
            if (![applied isEqualToString:dark ? NSAppearanceNameDarkAqua : NSAppearanceNameAqua]) return 31;
            NSMutableSet *names = [NSMutableSet set];
            visitViews(window.contentView, names);
            for (NSString *name in @[@"Compare flows", @"Refresh files", @"Files", @"Inspector",
                                     @"Tests", @"Callers", @"Callees", @"Neighborhood depth", @"Project folder"]) {
                if (![names containsObject:name]) {
                    NSLog(@"Missing AX name %@ from %@", name, names);
                    return 32;
                }
            }
            return 0;
        }
        return 30;
    }
}
