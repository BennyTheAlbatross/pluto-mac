#import <Cocoa/Cocoa.h>
int main(){ @autoreleasepool{
[NSApplication sharedApplication]; [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
NSWindow *w=[[NSWindow alloc] initWithContentRect:NSMakeRect(80,80,470,270) styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskResizable backing:NSBackingStoreBuffered defer:NO];
w.minSize=NSMakeSize(320,190);
w.title=@"Pluto desktop test (closes automatically)";
NSWindow *other=[[NSWindow alloc] initWithContentRect:NSMakeRect(500,80,470,270) styleMask:15 backing:NSBackingStoreBuffered defer:NO];other.title=@"Other";[other orderFront:nil];
[w makeKeyAndOrderFront:nil];[NSApp activateIgnoringOtherApps:YES];
[NSTimer scheduledTimerWithTimeInterval:40 repeats:NO block:^(NSTimer *timer){ [NSApp terminate:nil]; }];
[NSApp run];return 0;}}
