#import <Cocoa/Cocoa.h>
int main(int argc,char**argv){ @autoreleasepool {
 if(argc==2){
 NSBitmapImageRep *b=[[NSBitmapImageRep alloc]initWithBitmapDataPlanes:NULL pixelsWide:3840 pixelsHigh:2160 bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
 NSGraphicsContext.currentContext=[NSGraphicsContext graphicsContextWithBitmapImageRep:b];
 NSGradient *g=[[NSGradient alloc]initWithStartingColor:[NSColor colorWithSRGBRed:.075 green:.15 blue:.22 alpha:1] endingColor:[NSColor colorWithSRGBRed:.024 green:.039 blue:.071 alpha:1]];
 [g drawInRect:NSMakeRect(0,0,3840,2160) relativeCenterPosition:NSMakePoint(-.55,.4)];
 srand(45);
 for(int i=0;i<5300;i++){CGFloat r=i%53?1+rand()%13/10.:3.5;
 [[NSColor colorWithSRGBRed:.72 green:i%7?.91:.7 blue:1 alpha:.13+rand()%75/100.] setFill];
 [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(rand()%3840,rand()%2160,r,r)] fill];}
 return ![[b representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:@(argv[1]) atomically:YES];}
 NSWorkspace *w=NSWorkspace.sharedWorkspace;
 for(NSScreen *s in NSScreen.screens){
 unsigned n=[s.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
 NSString *old=[w desktopImageURLForScreen:s].path;
 if(argc==1){printf("%u\t%s\n",n,old.UTF8String?:"");continue;}
 if(atoi(argv[1]) && n!=atoi(argv[1]))continue;
 if(![old isEqualToString:@(argv[2])]){
 NSError *e=nil;
 if(![w setDesktopImageURL:[NSURL fileURLWithPath:@(argv[2])] forScreen:s options:@{} error:&e]){NSLog(@"%@",e);return 1;}}
 }[NSDistributedNotificationCenter.defaultCenter postNotificationName:@"local.pluto.wallpaper" object:nil userInfo:nil deliverImmediately:YES];return 0;}}
