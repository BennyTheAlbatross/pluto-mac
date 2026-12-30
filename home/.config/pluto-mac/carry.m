// Carry a focused window with macOS Control-arrow. Never open the overview.
#import <Cocoa/Cocoa.h>
#import <unistd.h>

extern AXError _AXUIElementGetWindow(AXUIElementRef, CGWindowID *);
static void post(CGEventRef event, CGEventFlags flags) {
    CGEventSetFlags(event, flags);
    CGEventPost(kCGHIDEventTap,event);
    CFRelease(event);
}
static void key(CGKeyCode code, bool down, CGEventFlags flags) {
    post(CGEventCreateKeyboardEvent(NULL,code,down),flags);
}
static bool busy(void) {
    CGEventFlags f=CGEventSourceFlagsState(kCGEventSourceStateHIDSystemState);
    return (f & (kCGEventFlagMaskControl|kCGEventFlagMaskAlternate|
                 kCGEventFlagMaskShift|kCGEventFlagMaskCommand)) ||
           CGEventSourceButtonState(kCGEventSourceStateHIDSystemState,0);
}
static CGPoint pointer(void) {
    CGEventRef e=CGEventCreate(NULL);
    CGPoint p=CGEventGetLocation(e);
    CFRelease(e);
    return p;
}
static bool titlePoint(CGWindowID wid, CGPoint *out) {
    NSArray *list=CFBridgingRelease(CGWindowListCopyWindowInfo(
        kCGWindowListOptionIncludingWindow,wid));
    NSDictionary *info=list.firstObject;
    CGRect frame;
    if (![info[(__bridge id)kCGWindowIsOnscreen] boolValue] ||
        !CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)
             info[(__bridge id)kCGWindowBounds],&frame) || frame.size.width<130) return false;
    AXUIElementRef sys=AXUIElementCreateSystemWide();
    bool ok=false;
    for (NSNumber *ratio in @[@0.5,@0.65,@0.4]) {
        CGPoint p=CGPointMake(frame.origin.x+frame.size.width*ratio.doubleValue,frame.origin.y+6);
        AXUIElementRef hit=NULL;
        if (AXUIElementCopyElementAtPosition(sys,p.x,p.y,&hit)) continue;
        CFTypeRef role=NULL, parent=NULL;
        AXUIElementCopyAttributeValue(hit,kAXRoleAttribute,&role);
        AXUIElementCopyAttributeValue(hit,kAXWindowAttribute,&parent);
        CGWindowID found=0;
        _AXUIElementGetWindow(parent?(AXUIElementRef)parent:hit,&found);
        CFArrayRef actions=NULL;
        AXUIElementCopyActionNames(hit,&actions);
        bool clickable=actions && CFArrayContainsValue(actions,
             CFRangeMake(0,CFArrayGetCount(actions)),kAXPressAction);
        ok=found==wid && !clickable && role &&
           (CFEqual(role,kAXWindowRole)||CFEqual(role,kAXGroupRole)||
            CFEqual(role,kAXToolbarRole)||CFEqual(role,kAXStaticTextRole));
        if (actions) CFRelease(actions);
        if (role) CFRelease(role);
        if (parent) CFRelease(parent);
        CFRelease(hit);
        if (ok) { *out=p; break; }
    }
    CFRelease(sys);
    return ok;
}
int main(int argc,char **argv) { @autoreleasepool {
    if (argc!=3 || !AXIsProcessTrusted() || !CGPreflightPostEventAccess()) return 2;
    CGWindowID wid=(CGWindowID)strtoul(argv[1],NULL,10);
    int steps=atoi(argv[2]);
    if (!steps || steps < -15 || steps > 15) return 3;
    for (int i=0;i<60 && busy();i++) usleep(20000);
    CGPoint p=CGPointZero,old=pointer();
    if (busy() || (wid && !titlePoint(wid,&p))) return 4;
    if (wid) {
        post(CGEventCreateMouseEvent(NULL,kCGEventMouseMoved,p,0),0);
        usleep(40000);
        CGPoint check;
        if (busy() || !CGPointEqualToPoint(pointer(),p) ||
            !titlePoint(wid,&check) || !CGPointEqualToPoint(check,p)) return 5;
        post(CGEventCreateMouseEvent(NULL,kCGEventLeftMouseDown,p,0),0);
        usleep(80000);
    }
    CGKeyCode arrow=steps>0?124:123;
    CGEventFlags flags=kCGEventFlagMaskControl|kCGEventFlagMaskNumericPad|kCGEventFlagMaskSecondaryFn;
    for (int i=0;i<abs(steps);++i) {
        key(59,true,kCGEventFlagMaskControl);
        usleep(40000);
        key(arrow,true,flags);
        usleep(45000);
        key(arrow,false,flags);
        key(59,false,0);
        usleep(520000);
        if (wid && !CGPointEqualToPoint(pointer(),p)) break;
    }
    if (wid) {
        CGPoint end=pointer();
        post(CGEventCreateMouseEvent(NULL,kCGEventLeftMouseUp,end,0),0);
        if (CGPointEqualToPoint(end,p)) CGWarpMouseCursorPosition(old);
    }
    return 0;
}}
