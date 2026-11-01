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
static NSDictionary *metadata(AVAsset *a){
    AVAssetTrack *v=[a tracksWithMediaType:AVMediaTypeVideo].firstObject;
    AVAssetTrack *s=[a tracksWithMediaType:AVMediaTypeAudio].firstObject;
    if ((!v&&!s)||!CMTIME_IS_NUMERIC(a.duration)) return fail(@"unreadable or unsupported media");
    CGRect b=v?boundsOf(v):CGRectZero;
    return @{@"seconds":@(CMTimeGetSeconds(a.duration)),@"width":@(b.size.width),@"height":@(b.size.height),
        @"source_fps":@(v?v.nominalFrameRate:0),@"audio":@(s!=nil),@"video":@(v!=nil)};
}
static CGRect box(NSArray *r,CGSize canvas){
    return CGRectMake([r[0] doubleValue]*canvas.width,[r[1] doubleValue]*canvas.height,[r[2] doubleValue]*canvas.width,[r[3] doubleValue]*canvas.height);
}
