#import <AVFoundation/AVFoundation.h>
#import <QuartzCore/QuartzCore.h>
#import <CoreText/CoreText.h>

static int num(NSDictionary *d,NSString *key) {return [d[key] intValue];}
static NSDictionary *fail(NSString *msg){return @{@"error":msg?:@"unknown media error"};}
static AVURLAsset *loadAsset(NSString *s){
    return [AVURLAsset URLAssetWithURL:[NSURL fileURLWithPath:s] options:@{AVURLAssetPreferPreciseDurationAndTimingKey:@YES}];
}
static CGRect boundsOf(AVAssetTrack *v){
    return CGRectStandardize(CGRectApplyAffineTransform((CGRect){CGPointZero,v.naturalSize},v.preferredTransform));
}
