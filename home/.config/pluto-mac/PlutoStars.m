#import <Cocoa/Cocoa.h>
#import <QuartzCore/QuartzCore.h>
#import <IOKit/ps/IOPowerSources.h>
static NSString *root;
static double rnd(void){return arc4random_uniform(100000)/100000.;}
static NSColor *rgb(int n,double a){return [NSColor colorWithSRGBRed:((n>>16)&255)/255. green:((n>>8)&255)/255. blue:(n&255)/255. alpha:a];}
@interface Sky:NSObject
@property(strong) NSPanel *panel;
@property(strong) CALayer *field,*planet;
@property(copy) NSString *current;
@property BOOL paused;
@end
@implementation Sky
-(void)build:(NSScreen *)s {
 NSRect frame=s.frame;
 _panel=[[NSPanel alloc]initWithContentRect:frame styleMask:NSWindowStyleMaskBorderless|NSWindowStyleMaskNonactivatingPanel backing:NSBackingStoreBuffered defer:NO];
 _panel.releasedWhenClosed=NO;
 _panel.hidesOnDeactivate=NO;
 _panel.level=CGWindowLevelForKey(kCGDesktopWindowLevelKey)+1;
 _panel.collectionBehavior=NSWindowCollectionBehaviorCanJoinAllSpaces|NSWindowCollectionBehaviorStationary|NSWindowCollectionBehaviorIgnoresCycle;
 _panel.ignoresMouseEvents=YES;
 _panel.hasShadow=NO;
 _panel.backgroundColor=rgb(0x0b101b,1);
 _panel.contentView.wantsLayer=YES;
 CALayer *base=_panel.contentView.layer;
 CGFloat w=frame.size.width,h=frame.size.height;
 _field=[CALayer layer];_field.frame=base.bounds;_field.masksToBounds=YES;
 [base addSublayer:_field];
 for(int i=0;i<3;i++){
 CAGradientLayer *g=[CAGradientLayer layer];g.type=kCAGradientLayerRadial;
 g.bounds=CGRectMake(0,0,w*.85,w*.85);g.position=CGPointMake(w*(.15+.35*i),h*(i==1?.72:.26));
 g.startPoint=CGPointMake(.5,.5);g.endPoint=CGPointMake(1,1);
 int color=i==1?0x25184d:0x063d52;
 g.colors=@[(__bridge id)rgb(color,.16).CGColor,(__bridge id)rgb(color,0).CGColor];
 [_field addSublayer:g];
 CABasicAnimation *a=[CABasicAnimation animationWithKeyPath:@"opacity"];a.fromValue=@.12;a.toValue=@.4;a.duration=24+i*3;a.autoreverses=YES;a.repeatCount=HUGE_VALF;[g addAnimation:a forKey:@"pulse"];
 }
 for(int i=0;i<90;i++){
 double theta=rnd()*M_PI*2,dx=cos(theta),dy=sin(theta);
 double radius=MIN(.5*w/fabs(dx),.5*h/fabs(dy))+14;
 double start=radius*(.025+.63*sqrt(rnd())),zEnd=start/radius;
 CALayer *star=[CALayer layer];star.bounds=CGRectMake(0,0,3.8,1.6);star.cornerRadius=.8;
 star.backgroundColor=rgb(rnd()<.16?0xc9d1ff:(rnd()<.3?0xfff0cf:0xdcecff),.64).CGColor;
 star.transform=CATransform3DMakeRotation(theta,0,0,1);
 [_field addSublayer:star];
 NSMutableArray *points=[NSMutableArray array];
 for(int j=0;j<=80;j++){
 double t=j/80.,r=start/(1-t*(1-zEnd));
 [points addObject:[NSValue valueWithPoint:NSMakePoint(w*.5+dx*r,h*.5+dy*r)]];
 }
 CAKeyframeAnimation *pos=[CAKeyframeAnimation animationWithKeyPath:@"position"];pos.values=points;
 CAKeyframeAnimation *alpha=[CAKeyframeAnimation animationWithKeyPath:@"opacity"];alpha.values=@[@0,@.35,@.78,@1,@0];alpha.keyTimes=@[@0,@.07,@.8,@.98,@1];
 CABasicAnimation *size=[CABasicAnimation animationWithKeyPath:@"transform.scale"];size.fromValue=@.25;size.toValue=@1.1;
 CAAnimationGroup *flight=[CAAnimationGroup animation];flight.duration=(1-zEnd)/.018;
 for(CAAnimation *a in @[pos,alpha,size])a.duration=flight.duration;
 flight.animations=@[pos,alpha,size];flight.repeatCount=HUGE_VALF;flight.timeOffset=rnd()*flight.duration;
 [star addAnimation:flight forKey:@"flight"];
 }
 _planet=[CALayer layer];_planet.contentsGravity=kCAGravityResizeAspect;
 _planet.position=CGPointMake(w/2,h/2);
 [base addSublayer:_planet];
 _current=nil;_paused=NO;
}
-(void)refresh {
 NSWorkspace *ws=NSWorkspace.sharedWorkspace;
 if(NSScreen.screens.count!=1 || [[NSFileManager defaultManager] fileExistsAtPath:[root stringByAppendingPathComponent:@"static"]] || [[NSFileManager defaultManager] fileExistsAtPath:[root stringByAppendingPathComponent:@"disabled"]]){[_panel orderOut:nil];_panel=nil;_field=nil;_planet=nil;return;}
 NSScreen *s=NSScreen.screens.firstObject;
 NSString *path=[ws desktopImageURLForScreen:s].path;
 NSString *dir=[NSHomeDirectory() stringByAppendingPathComponent:@"Pictures/omarchy-themes/pluto-neon"];
 if(![path.stringByDeletingLastPathComponent isEqual:dir]){[_panel orderOut:nil];_panel=nil;_field=nil;_planet=nil;return;}
 if(!_panel||!NSEqualRects(_panel.frame,s.frame)){[_panel orderOut:nil];[self build:s];}
 BOOL stop=ws.accessibilityDisplayShouldReduceMotion||NSProcessInfo.processInfo.lowPowerModeEnabled;
 CFTypeRef info=IOPSCopyPowerSourcesInfo();
 float speed=1;
 if(info){CFStringRef source=IOPSGetProvidingPowerSourceType(info);if(source&&CFEqual(source,CFSTR("Battery Power")))speed=.5;CFRelease(info);}
 if(stop)speed=0;
 if(_field.speed!=speed){
 CFTimeInterval now=CACurrentMediaTime(),t=[_field convertTime:now fromLayer:nil];
 _field.beginTime=now;_field.timeOffset=t;_field.speed=speed;
 _paused=stop;
 }
 NSString *name=path.lastPathComponent.stringByDeletingPathExtension;
 if(![_current isEqual:name]){
 NSImage *img=[[NSImage alloc]initWithContentsOfFile:[root stringByAppendingFormat:@"/overlays/%@.png",name]];
 if(!img&&![name isEqual:@"sol"]){[_panel orderOut:nil];_current=nil;return;}
 CGFloat dim=[@{@"mercury":@640,@"jupiter":@560,@"saturn":@640}[name] doubleValue]?:480;
 dim=MIN(dim,.8*MIN(s.frame.size.width,s.frame.size.height));
 [CATransaction begin];[CATransaction setDisableActions:YES];
 if(_current&&!ws.accessibilityDisplayShouldReduceMotion){CATransition *fade=[CATransition animation];fade.type=kCATransitionFade;fade.duration=.10;[_planet addAnimation:fade forKey:@"fade"];}
 _planet.bounds=CGRectMake(0,0,dim,dim);
 _planet.contents=img?(__bridge id)[img CGImageForProposedRect:NULL context:nil hints:nil]:nil;
 [CATransaction commit];_current=name;
 [_panel orderFrontRegardless];
 }
}
@end
int main(){@autoreleasepool{
 [NSApplication sharedApplication];[NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
 root=[NSHomeDirectory() stringByAppendingPathComponent:@".config/pluto-mac"];
 Sky *sky=[Sky new];
 [NSDistributedNotificationCenter.defaultCenter addObserverForName:@"local.pluto.wallpaper" object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note){[sky refresh];}];
 [sky refresh];
 [NSTimer scheduledTimerWithTimeInterval:.4 repeats:YES block:^(NSTimer *timer){[sky refresh];}];
 [NSTimer scheduledTimerWithTimeInterval:3 repeats:NO block:^(NSTimer *timer){
 fprintf(stderr,"planet=%s visible=%d level=%ld stars=%lu speed=%.2f animation=%s\n",sky.current.UTF8String?:"none",sky.panel.visible,(long)sky.panel.level,(unsigned long)sky.field.sublayers.count-3,sky.field.speed,[sky.field.sublayers.lastObject animationForKey:@"flight"]?"ready":"absent");}];
 for(int i=1;i<=2;i++)[NSTimer scheduledTimerWithTimeInterval:3+i repeats:NO block:^(NSTimer *timer){
 CALayer *star=sky.field.sublayers.lastObject.presentationLayer;
 fprintf(stderr,"sample %d planet=%s position=%.3f,%.3f\n",i,sky.current.UTF8String?:"none",star.position.x,star.position.y);}];
 [NSApp run];return 0;}}
