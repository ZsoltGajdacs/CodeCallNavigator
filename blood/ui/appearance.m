#import <AppKit/AppKit.h>

// Blood pins the window's appearance. Read the application on the UI thread
// so a change of system appearance remains visible behind that override.
uint64_t ccn_system_dark(void) {
    NSAppearance *appearance = NSApplication.sharedApplication.effectiveAppearance;
    NSAppearanceName name = [appearance bestMatchFromAppearancesWithNames:
        @[NSAppearanceNameAqua, NSAppearanceNameDarkAqua]];
    return [name isEqualToString:NSAppearanceNameDarkAqua];
}

uint64_t ccn_reduced_motion(void) {
    return NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion;
}

// Standard Blood windows extend their content under the traffic lights.
// Only the process's workspace owns a draggable identity strip.
static NSWindow *workspaceWindow(void) {
    for (NSWindow *window in NSApp.windows) {
        if ([window.title isEqualToString:@"CodeCallNavigator"]) return window;
    }
    return nil;
}

uint64_t ccn_titlebar_inset(void) {
    static id monitor;
    if (!monitor) {
        monitor = [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskLeftMouseDown
            handler:^NSEvent *(NSEvent *event) {
                NSWindow *window = event.window;
                if (!window || window != workspaceWindow() ||
                    (window.styleMask & NSWindowStyleMaskFullScreen)) return event;
                NSPoint point = event.locationInWindow;
                if (point.y < NSHeight(window.contentView.bounds) - 42) return event;
                for (NSUInteger index = NSWindowCloseButton; index <= NSWindowZoomButton; ++index) {
                    NSButton *button = [window standardWindowButton:index];
                    if (NSPointInRect([button convertPoint:point fromView:nil], button.bounds)) return event;
                }
                if (event.clickCount == 2) [window performZoom:nil];
                else [window performWindowDragWithEvent:event];
                return nil;
            }];
    }
    NSWindow *window = workspaceWindow();
    NSButton *zoom = [window standardWindowButton:NSWindowZoomButton];
    if (!zoom || zoom.hiddenOrHasHiddenAncestor || (window.styleMask & NSWindowStyleMaskFullScreen)) return 0;
    return (uint64_t)ceil(NSMaxX([zoom convertRect:zoom.bounds toView:nil]));
}
