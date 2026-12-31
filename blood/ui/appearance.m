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

uint64_t ccn_double_click_ms(void) {
    return (uint64_t)llround(NSEvent.doubleClickInterval * 1000);
}

// Blood 0.0.28 has no magnify event. Keep only the workspace's logical
// points and incremental scale until the UI thread finishes polling.
typedef struct { float x, y, factor; } GraphPinch;
enum { pinchCapacity = 128 };
static GraphPinch pinchQueue[pinchCapacity];
static unsigned pinchStart, pinchCount;

uint64_t ccn_pinch_next(float *data, uint64_t count) {
    static id monitor;
    if (!monitor) {
        monitor = [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskMagnify
            handler:^NSEvent *(NSEvent *event) {
                NSWindow *window = event.window;
                if (!window.isKeyWindow || window != workspaceWindow()) return event;
                if (event.phase == NSEventPhaseCancelled) {
                    pinchCount = 0;
                    return event;
                }
                float factor = 1 + event.magnification;
                if (!isfinite(factor) || factor <= 0 || factor == 1) return event;
                NSView *view = window.contentView;
                NSPoint point = [view convertPoint:event.locationInWindow fromView:nil];
                if (!view.isFlipped) point.y = NSMaxY(view.bounds) - point.y;
                if (pinchCount == pinchCapacity) {
                    pinchQueue[(pinchStart + pinchCount - 1) % pinchCapacity].factor *= factor;
                } else {
                    pinchQueue[(pinchStart + pinchCount++) % pinchCapacity] =
                        (GraphPinch){point.x, point.y, factor};
                }
                return event;
            }];
    }
    if (!pinchCount || count < 3) return 0;
    if (!workspaceWindow().isKeyWindow) {
        pinchCount = 0;
        return 0;
    }
    GraphPinch sample = pinchQueue[pinchStart];
    pinchStart = (pinchStart + 1) % pinchCapacity;
    --pinchCount;
    data[0] = sample.x;
    data[1] = sample.y;
    data[2] = sample.factor;
    return 1;
}
