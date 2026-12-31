// Local Pluto patch. Coordinates are global display points, origin top left.
#include <ApplicationServices/ApplicationServices.h>
#include <unistd.h>
#include "bar.h"
static double corner_since, left_since;
static bool borrowed;
static bool menu_tracking(CGRect display) {
  CFArrayRef list = CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly|kCGWindowListExcludeDesktopElements,kCGNullWindowID);
  if (!list) return false;
  bool open=false;
  for (CFIndex i=0; i<CFArrayGetCount(list); ++i) {
    CFDictionaryRef w=CFArrayGetValueAtIndex(list,i);
    int layer=0;
    CFNumberRef n=CFDictionaryGetValue(w,kCGWindowLayer);
    if(!n || !CFNumberGetValue(n,kCFNumberIntType,&layer))continue;
    // WindowServer can list our parked popups as on-screen at (-9999,-9999).
    int owner=0;
    CFNumberRef pid=CFDictionaryGetValue(w,kCGWindowOwnerPID);
    if(pid && CFNumberGetValue(pid,kCFNumberIntType,&owner) && owner==getpid())continue;
    CGRect r;
    if(layer>=kCGPopUpMenuWindowLevel && layer<=kCGPopUpMenuWindowLevel+2 &&
       CGRectMakeWithDictionaryRepresentation(CFDictionaryGetValue(w,kCGWindowBounds),&r)
       && CGRectIntersectsRect(display,r) && r.size.height>12 && r.size.width>24){open=true;break;}
  }
  CFRelease(list);
  return open;
}
static void pluto_hide(bool hidden) {
  windows_freeze();
  bar_manager_set_hidden(&g_bar_manager,0,hidden);
  bar_manager_refresh(&g_bar_manager,true);
  windows_unfreeze();
  borrowed=hidden;
  corner_since=left_since=0;
}
static void pluto_poll(CFRunLoopTimerRef timer,void *ctx){
  if(g_bar_manager.frozen||g_bar_manager.bar_count<1)return;
  if(g_bar_manager.bar_count!=1){if(borrowed)pluto_hide(false);return;}
  struct bar *bar=g_bar_manager.bars[0];
  if(!bar)return;
  if(!borrowed && (!bar->shown||bar->hidden)){corner_since=0;return;}
  if(borrowed && !bar->hidden){borrowed=false;left_since=0;return;}
  CGEventRef ev=CGEventCreate(NULL);
  if(!ev)return;
  CGPoint p=CGEventGetLocation(ev);CFRelease(ev);
  CGRect display=CGDisplayBounds(bar->did);
  double x=p.x-display.origin.x,y=p.y-display.origin.y,now=CFAbsoluteTimeGetCurrent();
  bool down=CGEventSourceButtonState(kCGEventSourceStateCombinedSessionState,kCGMouseButtonLeft);
#ifdef PLUTO_TEST
  static double first;
  if(!first)first=now;
  double elapsed=now-first;
  x=elapsed<1.2 ? 3 : 80;
  y=elapsed<1.8 ? 1 : 100;
  down=false;
#endif
  if(!borrowed){
    if(x<0 || x>=12 || y<0 || y>=12 || down){corner_since=0;return;}
    if(!corner_since)corner_since=now;
    if(now-corner_since>=.195)pluto_hide(true);
  } else {
    if((x>=0 && x<display.size.width && y>=0 && y<39)||down){left_since=0;return;}
    if(!left_since)left_since=now;
    if(now-left_since>=.23) {
      if(menu_tracking(display)){left_since=now;return;}
      pluto_hide(false);
    }
  }
}
static void pluto_start(void){
  CFRunLoopTimerRef t=CFRunLoopTimerCreate(NULL,CFAbsoluteTimeGetCurrent()+.5,.04,0,0,pluto_poll,NULL);
  CFRunLoopAddTimer(CFRunLoopGetMain(),t,kCFRunLoopCommonModes);
  CFRelease(t);
}
