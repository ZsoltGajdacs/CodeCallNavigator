#import <AppKit/AppKit.h>

// Test-only. Change this process's effective appearance without changing
// system preferences or sending events to another process.
uint64_t ccn_probe_appearance(uint64_t dark) {
    NSApp.appearance = [NSAppearance appearanceNamed:dark ? NSAppearanceNameDarkAqua : NSAppearanceNameAqua];
    return NSApp.appearance != nil;
}

static void collectNames(id item, NSMutableSet<NSString *> *names, NSUInteger depth, BOOL buttonsOnly) {
    if (!item || depth > 24) return;
    BOOL include = !buttonsOnly || ([item respondsToSelector:@selector(accessibilityRole)] &&
                                    [[item accessibilityRole] isEqualToString:NSAccessibilityButtonRole]);
    if (include && [item respondsToSelector:@selector(accessibilityTitle)]) {
        NSString *title = [item accessibilityTitle];
        if (title.length) [names addObject:title];
    }
    if (include && [item respondsToSelector:@selector(accessibilityLabel)]) {
        NSString *label = [item accessibilityLabel];
        if (label.length) [names addObject:label];
    }
    if ([item respondsToSelector:@selector(accessibilityChildren)]) {
        for (id child in [item accessibilityChildren]) collectNames(child, names, depth + 1, buttonsOnly);
    }
}

static void visitViews(NSView *view, NSMutableSet<NSString *> *names, BOOL buttonsOnly) {
    collectNames(view, names, 0, buttonsOnly);
    for (NSView *child in view.subviews) visitViews(child, names, buttonsOnly);
}

uint64_t ccn_probe_controls(uint64_t dark) {
    @autoreleasepool {
        for (NSWindow *window in NSApp.windows) {
            if (![window.title isEqualToString:@"Control verification"]) continue;
            NSAppearanceName applied = [window.effectiveAppearance bestMatchFromAppearancesWithNames:
                @[NSAppearanceNameAqua, NSAppearanceNameDarkAqua]];
            if (![applied isEqualToString:dark ? NSAppearanceNameDarkAqua : NSAppearanceNameAqua]) return 31;
            NSMutableSet *names = [NSMutableSet set];
            visitViews(window.contentView, names, NO);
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

static BOOL hasCommand(NSMenu *menu, SEL action, NSString *key, NSEventModifierFlags modifiers) {
    for (NSMenuItem *item in menu.itemArray) {
        if (item.action == action && [item.keyEquivalent isEqualToString:key] &&
            item.keyEquivalentModifierMask == modifiers) return YES;
    }
    return NO;
}

static BOOL shellMenus(void) {
    NSMenu *bar = NSApp.mainMenu;
    if (!bar.numberOfItems) return NO;
    NSEventModifierFlags cmd = NSEventModifierFlagCommand;
    NSMenu *edit = nil, *view = nil;
    for (NSMenuItem *item in bar.itemArray) {
        if ([item.submenu.title isEqualToString:@"Edit"]) edit = item.submenu;
        if ([item.submenu.title isEqualToString:@"View"]) view = item.submenu;
    }
    return hasCommand([bar itemAtIndex:0].submenu, NSSelectorFromString(@"cmdQuit:"), @"q", cmd)
        && hasCommand(edit, @selector(copy:), @"c", cmd)
        && hasCommand(edit, @selector(paste:), @"v", cmd)
        && hasCommand(view, @selector(toggleFullScreen:), @"f", cmd | NSEventModifierFlagControl)
        && hasCommand(NSApp.windowsMenu, @selector(performClose:), @"w", cmd);
}

// Blood owns the event pump and the deadline. Poll each step until 0 (done)
// or an error (>=40). Returning 1 after issuing each command lets the real
// window delegate receive resize and Space transition events between calls.
uint64_t ccn_probe_shell(uint64_t step, uint64_t width, uint64_t height) {
    static __weak NSWindow *target;
    static uint64_t next;
    static NSSize windowed;
    static BOOL issued, transitioned;
    static id observer;
    @autoreleasepool {
        if (![NSThread isMainThread] || step > 4 || step > next) return 40;
        if (step < next) return 0;
        if (step == 0) {
            NSWindow *found = nil;
            for (NSWindow *candidate in NSApp.windows) {
                if (![candidate.title isEqualToString:@"CodeCallNavigator"]) continue;
                if (found) return 41;
                found = candidate;
            }
            if (!found.isVisible) return 1;
            if (!shellMenus()) return 42;
            NSMutableSet *names = [NSMutableSet set];
            visitViews(found.contentView, names, YES);
            if (![names containsObject:@"Files"] || ![names containsObject:@"Inspector"]) return 1;
            target = found;
            next++;
            return 0;
        }
        NSWindow *window = target;
        if (!window || ![window.title isEqualToString:@"CodeCallNavigator"]) return 43;
        if (step <= 2) {
            NSSize available = window.screen.visibleFrame.size;
            NSSize size = step == 1 ? NSMakeSize(1050, 680)
                : NSMakeSize(MAX(1050, MIN(1420, available.width)), MAX(680, MIN(900, available.height)));
            if (!issued) {
                issued = YES;
                [window setContentSize:size];
                return 1;
            }
            if (!NSEqualSizes(window.contentView.bounds.size, size)) return 1;
            windowed = size;
        } else {
            BOOL entering = step == 3;
            BOOL fullscreen = (window.styleMask & NSWindowStyleMaskFullScreen) != 0;
            if (!issued) {
                if (fullscreen == entering) return 44;
                issued = YES;
                transitioned = NO;
                NSNotificationName name = entering ? NSWindowDidEnterFullScreenNotification
                                                   : NSWindowDidExitFullScreenNotification;
                observer = [NSNotificationCenter.defaultCenter addObserverForName:name object:window
                    queue:nil usingBlock:^(NSNotification *note) { transitioned = YES; }];
                [window toggleFullScreen:nil];
                return 1;
            }
            if (!transitioned) return 1;
            [NSNotificationCenter.defaultCenter removeObserver:observer];
            observer = nil;
            if (fullscreen != entering) return 45;
        }
        NSSize actual = window.contentView.bounds.size;
        if (width != (uint64_t)actual.width || height != (uint64_t)actual.height) return 1;
        if (step == 4 && !NSEqualSizes(windowed, actual)) return 46;
        issued = NO;
        next++;
        return 0;
    }
}
