#import <AppKit/AppKit.h>

// Blood pins the window's appearance. Read the application on the UI thread
// so a change of system appearance remains visible behind that override.
uint64_t ccn_system_dark(void) {
    NSAppearance *appearance = NSApplication.sharedApplication.effectiveAppearance;
    NSAppearanceName name = [appearance bestMatchFromAppearancesWithNames:
        @[NSAppearanceNameAqua, NSAppearanceNameDarkAqua]];
    return [name isEqualToString:NSAppearanceNameDarkAqua];
}
