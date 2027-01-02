#import <AppKit/AppKit.h>
#import <objc/runtime.h>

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
        // Compare the rendered icon with Rune's max(20, clearance + 12)
        // independently of Blood's titlebar API. Width carries x in sixteenths.
        if (step == 20) {
            if (![NSThread isMainThread] || !target.isVisible) return 40;
            CGFloat clearance = 0;
            if (!(target.styleMask & NSWindowStyleMaskFullScreen)) {
                NSButton *zoom = [target standardWindowButton:NSWindowZoomButton];
                if (!zoom || zoom.hiddenOrHasHiddenAncestor) return 47;
                NSRect button = [zoom convertRect:zoom.bounds toView:nil];
                if (NSMidX(button) < NSWidth(target.frame) / 2) clearance = NSMaxX(button);
            }
            return fabs(width / 16.0 - MAX(20.0, clearance + 12.0)) <= 0.5 ? 0 : 48;
        }
        // Lookup uses the same visible window, without advancing the resize
        // and full-screen sequence. Wait for the presented AX tree to arrive.
        if (step == 10 || step == 11) {
            if (![NSThread isMainThread] || !target.isVisible) return 40;
            NSMutableSet *names = [NSMutableSet set];
            visitViews(target.contentView, names, NO);
            NSArray *expected = step == 10
                ? @[@"Search classes and methods", @"Method · Clone · Owner 0"]
                : @[@"Copy signature · RootEntry()", @"Copy location · main.rs:1", @"Callers (62)"];
            for (NSString *name in expected) {
                if (![names containsObject:name]) return 1;
            }
            return 0;
        }
        if (![NSThread isMainThread] || step > 4 || step > next) return 40;
        if (step < next) return 0;
        if (step == 0) {
            NSWindow *found = nil;
            for (NSWindow *candidate in NSApp.windows) {
                if (![candidate.title isEqualToString:@"CodeCallNavigator"]) continue;
                if (found) return 41;
                found = candidate;
            }
            // Key-window status and menu bindings belong to the live AppKit host.
            if (!found.isVisible || !found.isKeyWindow) return 1;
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

static NSButton *clearButton(NSView *view) {
    if ([view isKindOfClass:NSButton.class] && [((NSButton *)view).title isEqualToString:@"Clear cache"]) {
        return (NSButton *)view;
    }
    for (NSView *child in view.subviews) {
        NSButton *button = clearButton(child);
        if (button) return button;
    }
    return nil;
}

// Exercise only the modal UI belonging to this probe. Never post
// keyboard events to the session or drive a panel in another app.
uint64_t ccn_probe_dialog(uint64_t step) {
    if (![NSThread isMainThread]) return 0;
    if (step < 2) {
        NSString *path = [NSProcessInfo.processInfo.environment objectForKey:@"CCN_PICKER_FIXTURE"];
        if (!path || ![path hasSuffix:@"例"]) return 0;
        NSURL *folder = [NSURL fileURLWithPath:path isDirectory:YES];
        // A system-hosted open panel need not appear in NSApp.windows.
        // Observe the next real panel in this disposable process only.
        // Restore the factory before returning the original AppKit instance.
        Method factory = class_getClassMethod(NSOpenPanel.class, @selector(openPanel));
        if (!factory) return 0;
        IMP original = method_getImplementation(factory);
        IMP observe = imp_implementationWithBlock(^NSOpenPanel *(Class receiver) {
            method_setImplementation(factory, original);
            NSOpenPanel *panel = ((NSOpenPanel *(*)(Class, SEL))original)(receiver, @selector(openPanel));
            panel.directoryURL = folder;
            // Do not synthesize user consent in a system-hosted picker.
            // Verify the panel settings and Unicode path, then cancel.
            NSTimer *driver = [NSTimer timerWithTimeInterval:0.8 repeats:NO block:^(NSTimer *timer) {
                BOOL valid = panel.canChooseDirectories && !panel.canChooseFiles && !panel.allowsMultipleSelection
                    && [panel.directoryURL.URLByResolvingSymlinksInPath.path isEqual:folder.URLByResolvingSymlinksInPath.path];
                [panel cancel:nil];
                if (!valid) exit(97);
            }];
            [NSRunLoop.mainRunLoop addTimer:driver forMode:NSModalPanelRunLoopMode];
            [NSRunLoop.mainRunLoop addTimer:driver forMode:NSRunLoopCommonModes];
            return panel;
        });
        method_setImplementation(factory, observe);
        return 1;
    }
    for (NSWindow *parent in NSApp.windows) {
        if (![parent.title isEqualToString:@"CodeCallNavigator"]) continue;
        NSWindow *sheet = parent.attachedSheet;
        if (!sheet || !sheet.visible || !sheet.keyWindow) continue;
        NSButton *confirm = clearButton(sheet.contentView);
        if (!confirm || !confirm.enabled) continue;
        // A destructive button need not be the default Return action.
        // Confirm with Space on the focused button, cancel with Escape.
        if (step == 3 && ![sheet makeFirstResponder:confirm]) continue;
        NSString *key = step == 2 ? @"\x1b" : @" ";
        for (NSUInteger i = 0; i < 2; i++) {
            NSEvent *event = [NSEvent keyEventWithType:i ? NSEventTypeKeyUp : NSEventTypeKeyDown location:NSZeroPoint
                modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:sheet.windowNumber
                context:nil characters:key charactersIgnoringModifiers:key isARepeat:NO keyCode:step == 2 ? 53 : 49];
            [sheet sendEvent:event];
        }
        return 1;
    }
    return 0;
}
