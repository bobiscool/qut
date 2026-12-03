#import <ImageIO/ImageIO.h>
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
static id codecName(AVAssetTrack *track){
    if(!track)return NSNull.null;
    CMFormatDescriptionRef desc=(__bridge CMFormatDescriptionRef)track.formatDescriptions.firstObject;
    if(!desc)return @"unknown";
    FourCharCode code=CMFormatDescriptionGetMediaSubType(desc);
    switch(code){
        case 'avc1':case 'avc3':return @"h264";
        case 'hvc1':case 'hev1':return @"hevc";
        case 'av01':return @"av1";
        case 'vp09':return @"vp9";
        case 'apco':case 'apcs':case 'apcn':case 'apch':case 'ap4h':case 'ap4x':return @"prores";
        case 'aac ':case 'aach':case 'aacp':return @"aac";
        case '.mp3':return @"mp3";
        case 'lpcm':return @"pcm";
        default:{
            UInt32 be=CFSwapInt32HostToBig(code);
            NSString *name=[[NSString alloc] initWithBytes:&be length:4 encoding:NSASCIIStringEncoding];
            return name?:[NSString stringWithFormat:@"0x%08x",(unsigned int)code];
        }
    }
}
static NSDictionary *metadata(AVAsset *a){
    AVAssetTrack *v=[a tracksWithMediaType:AVMediaTypeVideo].firstObject;
    AVAssetTrack *s=[a tracksWithMediaType:AVMediaTypeAudio].firstObject;
    if ((!v&&!s)||!CMTIME_IS_NUMERIC(a.duration)) return fail(@"unreadable or unsupported media");
    CGRect b=v?boundsOf(v):CGRectZero;
    return @{@"seconds":@(CMTimeGetSeconds(a.duration)),@"width":@(b.size.width),@"height":@(b.size.height),
        @"video_codec":codecName(v),@"audio_codec":codecName(s),@"source_fps":@(v?v.nominalFrameRate:0),@"audio":(s?@YES:@NO),@"video":(v?@YES:@NO)};
}
// Read interleaved float PCM incrementally. Use presentation time, including any
// initial track offset, and square before combining channels to avoid cancellation.
static NSDictionary *activity(AVAsset *asset, double power) {
    AVAssetTrack *v=[asset tracksWithMediaType:AVMediaTypeVideo].firstObject;
    AVAssetTrack *a=[asset tracksWithMediaType:AVMediaTypeAudio].firstObject;
    if(!v || !a) return fail(@"roughcut requires video and audio");
    double seconds=CMTimeGetSeconds(CMTimeRangeGetEnd(v.timeRange));
    if(!(seconds>0 && seconds<=1200)) return fail(@"roughcut needs a video of up to 20 minutes");
    int n=(int)ceil(seconds*50);
    typedef struct { double sum; NSUInteger count; } Bucket;
    NSMutableData *storage=[NSMutableData dataWithLength:n*sizeof(Bucket)];
    Bucket *bins=storage.mutableBytes;
    NSError *error=nil;
    AVAssetReader *reader=[[AVAssetReader alloc] initWithAsset:asset error:&error];
    if(!reader) return fail(error.localizedDescription);
    NSDictionary *settings=@{AVFormatIDKey:@(kAudioFormatLinearPCM),AVLinearPCMBitDepthKey:@32,
        AVLinearPCMIsFloatKey:@YES,AVLinearPCMIsBigEndianKey:@NO,AVLinearPCMIsNonInterleaved:@NO};
    AVAssetReaderTrackOutput *out=[AVAssetReaderTrackOutput assetReaderTrackOutputWithTrack:a outputSettings:settings];
    if(![reader canAddOutput:out]) return fail(@"cannot decode audio");
    [reader addOutput:out];
    reader.timeRange=CMTimeRangeMake(kCMTimeZero,CMTimeRangeGetEnd(v.timeRange));
    if(![reader startReading]) return fail(reader.error.localizedDescription);
    CMSampleBufferRef sample;
    while((sample=[out copyNextSampleBuffer])) {
        const AudioStreamBasicDescription *fmt=CMAudioFormatDescriptionGetStreamBasicDescription(CMSampleBufferGetFormatDescription(sample));
        CMBlockBufferRef data=CMSampleBufferGetDataBuffer(sample);
        double t=CMTimeGetSeconds(CMSampleBufferGetPresentationTimeStamp(sample));
        size_t frames=CMSampleBufferGetNumSamples(sample),length=0;
        char *ptr=NULL;
        if(!fmt || !isfinite(t) || !(fmt->mSampleRate>0) || !fmt->mChannelsPerFrame || !data ||
           CMBlockBufferGetDataPointer(data,0,&length,NULL,&ptr)!=kCMBlockBufferNoErr ||
           length<frames*fmt->mChannelsPerFrame*sizeof(float)) {
            CFRelease(sample);
            return fail(@"invalid audio buffer");
        }
        const float *pcm=(const float *)ptr;
        for(size_t i=0;i<frames;i++) {
            double time=t+i/fmt->mSampleRate;
            if(time<0 || time>=seconds) continue;
            Bucket *b=&bins[(int)floor(time*50)];
            for(unsigned ch=0;ch<fmt->mChannelsPerFrame;ch++) {
                double x=pcm[i*fmt->mChannelsPerFrame+ch];
                b->sum+=x*x;
                b->count++;
            }
        }
        CFRelease(sample);
    }
    if(reader.status!=AVAssetReaderStatusCompleted) return fail(reader.error.localizedDescription);
    NSMutableData *bits=[NSMutableData dataWithLength:n];
    for(int i=0;i<n;i++)
        ((char *)bits.mutableBytes)[i]=bins[i].count && bins[i].sum>=power*bins[i].count ? '1':'0';
    NSMutableDictionary *result=[metadata(asset) mutableCopy];
    result[@"seconds"]=@(seconds);
    result[@"activity"]=[[NSString alloc] initWithData:bits encoding:NSASCIIStringEncoding];
    return result;
}
static CGRect box(NSArray *r,CGSize canvas){
    return CGRectMake([r[0] doubleValue]*canvas.width,[r[1] doubleValue]*canvas.height,[r[2] doubleValue]*canvas.width,[r[3] doubleValue]*canvas.height);
}
static CGAffineTransform fit(AVAssetTrack *v,CGRect rect,NSArray *view,BOOL inset){
    CGRect b=boundsOf(v);
    CGFloat w=rect.size.width,h=rect.size.height,xScale=w/b.size.width,yScale=h/b.size.height;
    CGFloat scale=inset?MIN(xScale,yScale):MAX(xScale,yScale)*[view[0] doubleValue];
    CGFloat sw=scale*b.size.width,sh=scale*b.size.height;
    CGFloat x=inset?(w-sw)/2:MAX(w-sw,MIN(0,w/2-sw*[view[1] doubleValue]));
    CGFloat y=inset?(h-sh)/2:MAX(h-sh,MIN(0,h/2-sh*[view[2] doubleValue]));
    return CGAffineTransformConcat(v.preferredTransform,CGAffineTransformMake(scale,0,0,scale,
        rect.origin.x+x-b.origin.x*scale,rect.origin.y+y-b.origin.y*scale));
}
static CGColorRef rgba(NSString *hex){
    unsigned long c=strtoul(hex.UTF8String,NULL,16);
    if(hex.length==6)c=(c<<8)|255;
    return CGColorCreateGenericRGB(((c>>24)&255)/255.,((c>>16)&255)/255.,((c>>8)&255)/255.,(c&255)/255.);
}
static CGImageRef readImage(NSString *path,int cap){
    CGImageSourceRef src=CGImageSourceCreateWithURL((__bridge CFURLRef)[NSURL fileURLWithPath:path],NULL);
    if(!src)return NULL;
    NSDictionary *opt=@{(__bridge id)kCGImageSourceCreateThumbnailFromImageAlways:@YES,
        (__bridge id)kCGImageSourceCreateThumbnailWithTransform:@YES,
        (__bridge id)kCGImageSourceThumbnailMaxPixelSize:@(cap)};
    CGImageRef img=CGImageSourceCreateThumbnailAtIndex(src,0,(__bridge CFDictionaryRef)opt);
    CFRelease(src);return img;
}
static NSDictionary *sheet(AVAsset *a,NSString *file){
    NSDictionary *info=metadata(a);
    if(![info[@"video"] boolValue])return fail(@"sheet requires video");
    AVAssetImageGenerator *gen=[[AVAssetImageGenerator alloc]initWithAsset:a];
    gen.appliesPreferredTrackTransform=YES;
    gen.maximumSize=CGSizeMake(480,480);
    gen.requestedTimeToleranceBefore=gen.requestedTimeToleranceAfter=kCMTimeZero;
    double aspect=[info[@"width"] doubleValue]/MAX(1,[info[@"height"] doubleValue]);
    int w=MIN(400,MAX(1,round(400*aspect))),h=MIN(400,MAX(1,round(400/aspect)));
    CGColorSpaceRef space=CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    CGContextRef ctx=CGBitmapContextCreate(NULL,w*3,h*3,8,0,space,kCGImageAlphaNoneSkipLast);
    CGColorSpaceRelease(space);
    NSMutableArray *times=[NSMutableArray array];
    for(int i=0;i<9;i++){
        CMTime at=CMTimeMakeWithSeconds(CMTimeGetSeconds(a.duration)*(2*i+1)/18.,60000);
        CMTime actual;NSError *e=nil;
        CGImageRef img=[gen copyCGImageAtTime:at actualTime:&actual error:&e];
        if(!img){CGContextRelease(ctx);return fail(e.localizedDescription);}
        CGContextDrawImage(ctx,CGRectMake((i%3)*w,(2-i/3)*h,w,h),img);
        [times addObject:@(CMTimeGetSeconds(actual))];CGImageRelease(img);
    }
    CGImageRef full=CGBitmapContextCreateImage(ctx);CGContextRelease(ctx);
    NSMutableData *buf=[NSMutableData data];
    CGImageDestinationRef dst=CGImageDestinationCreateWithData((__bridge CFMutableDataRef)buf,CFSTR("public.jpeg"),1,NULL);
    CGImageDestinationAddImage(dst,full,NULL);
    BOOL good=CGImageDestinationFinalize(dst);
    CFRelease(dst);CGImageRelease(full);
    NSError *e=nil;
    if(!good||![buf writeToFile:file options:NSDataWritingWithoutOverwriting error:&e])return fail(e.localizedDescription?:@"cannot save sheet");
    return @{@"file":file,@"seconds":times};
}
static CALayer *title(NSDictionary *d,CGSize canvas,int fps){
    CGRect r=box(d[@"rect"],canvas);
    r.origin.y=canvas.height-CGRectGetMaxY(r);
    CALayer *bg=[CALayer layer];bg.frame=r;bg.masksToBounds=YES;
    if([d[@"image"] isKindOfClass:NSString.class]){
        CGImageRef picture=readImage(d[@"image"],MAX(canvas.width,canvas.height));
        if(!picture)return nil;
        bg.contents=(__bridge id)picture;bg.contentsGravity=kCAGravityResizeAspect;
        CGImageRelease(picture);
    }else{
    int size=[d[@"size"] isKindOfClass:NSNumber.class]?num(d,@"size"):36;

    CGColorRef fill=rgba([d[@"background"] isKindOfClass:NSString.class]?d[@"background"]:@"00000000");
    bg.backgroundColor=fill;CGColorRelease(fill);
    // Rasterize before export. Headless Core Animation need not run a display pass.
    CTFontRef font=CTFontCreateWithName(CFSTR("PingFangSC-Semibold"),size,NULL);
    CGColorRef color=rgba([d[@"color"] isKindOfClass:NSString.class]?d[@"color"]:@"ffffff");
    NSDictionary *attr=@{(__bridge NSString *)kCTFontAttributeName:(__bridge id)font,
                         (__bridge NSString *)kCTForegroundColorAttributeName:(__bridge id)color};
    NSMutableArray *lines=[NSMutableArray array];
    double w=1,lh=ceil(size*1.35);
    for (NSString *lineText in [d[@"text"] componentsSeparatedByString:@"\n"]){
        NSAttributedString *a=[[NSAttributedString alloc] initWithString:lineText attributes:attr];
        CTLineRef line=CTLineCreateWithAttributedString((__bridge CFAttributedStringRef)a);
        w=MAX(w,CTLineGetTypographicBounds(line,NULL,NULL,NULL)+4);
        [lines addObject:CFBridgingRelease(line)];
    }
    CGFloat k=MIN(1.,MIN(r.size.width/w,r.size.height/(lh*lines.count)));
    CGColorSpaceRef space=CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    CGContextRef ctx=CGBitmapContextCreate(NULL,ceil(r.size.width),ceil(r.size.height),8,0,space,kCGImageAlphaPremultipliedLast);
    CGColorSpaceRelease(space);
    if(!ctx){CGColorRelease(color);CFRelease(font);return nil;}
    CGContextScaleCTM(ctx,k,k);
    double y=(r.size.height/k+lh*lines.count)*.5-lh*.5;
    for(id entry in lines){
        CTLineRef line=(__bridge CTLineRef)entry;
        CGFloat asc=0,desc=0;
        CGFloat width=CTLineGetTypographicBounds(line,&asc,&desc,NULL);
        CGContextSetTextPosition(ctx,(r.size.width/k-width)/2,y-(asc-desc)/2);
        CTLineDraw(line,ctx);
        y-=lh;
    }
    CGImageRef img=CGBitmapContextCreateImage(ctx);
    bg.contents=(__bridge id)img;
    CGImageRelease(img);CGContextRelease(ctx);CGColorRelease(color);CFRelease(font);
    }
    bg.opacity=0;
    CAKeyframeAnimation *anim=[CAKeyframeAnimation animationWithKeyPath:@"opacity"];
    double f=(double)num(d,@"fade")/num(d,@"frames");
    anim.values=f>0?@[@0,@1,@1,@0]:@[@1,@1];
    anim.keyTimes=f>0?@[@0,@(f),@(1-f),@1]:@[@0,@1];
    anim.beginTime=AVCoreAnimationBeginTimeAtZero+(double)num(d,@"at")/fps;
    anim.duration=((double)num(d,@"frames")-.01)/fps;
    anim.removedOnCompletion=NO;
    [bg addAnimation:anim forKey:@"text"];
    if([d[@"end_rect"] isKindOfClass:NSArray.class]){
        CGRect z=box(d[@"end_rect"],canvas);
        CGPoint dest=CGPointMake(CGRectGetMidX(z),canvas.height-CGRectGetMidY(z));
        CABasicAnimation *move=[CABasicAnimation animationWithKeyPath:@"position"];
        move.fromValue=[NSValue valueWithPoint:bg.position];move.toValue=[NSValue valueWithPoint:dest];
        CABasicAnimation *scale=[CABasicAnimation animationWithKeyPath:@"transform"];
        scale.fromValue=[NSValue valueWithCATransform3D:CATransform3DIdentity];
        scale.toValue=[NSValue valueWithCATransform3D:CATransform3DMakeScale(z.size.width/r.size.width,z.size.height/r.size.height,1)];
        for(CABasicAnimation *a in @[move,scale]){a.removedOnCompletion=NO;a.beginTime=anim.beginTime;a.duration=anim.duration;[bg addAnimation:a forKey:a.keyPath];}
    }
    return bg;
}
#define T(x) CMTimeMake((x),fps)
#define R(x,d) CMTimeRangeMake(T(x),T(d))
static NSDictionary *work(NSDictionary *request){
    if(request[@"power"])return activity(loadAsset(request[@"src"]),[request[@"power"] doubleValue]);
    if(request[@"sheet"])return sheet(loadAsset(request[@"src"]),request[@"sheet"]);
    if(request[@"src"])return metadata(loadAsset(request[@"src"]));
    NSDictionary *p=request[@"plan"];
    int fps=num(p,@"fps"),n=num(p,@"frames");
    CGSize canvas=CGSizeMake(num(p,@"width"),num(p,@"height"));
    AVMutableComposition *movie=[AVMutableComposition composition];
    NSMutableArray *mix=[NSMutableArray array],*visual=[NSMutableArray array],*titles=[NSMutableArray array];
    NSMutableSet *cuts=[NSMutableSet setWithObjects:@0,@(n),nil];
    NSMutableDictionary *pool=[NSMutableDictionary dictionary];

    BOOL overlays=NO;
    for(NSDictionary *layer in p[@"layers"])
        if([layer[@"text"] isKindOfClass:NSString.class] || [layer[@"image"] isKindOfClass:NSString.class]) overlays=YES;
    NSArray *all=[p[@"clips"] arrayByAddingObjectsFromArray:p[@"layers"]];
    for(NSUInteger i=0;i<all.count;i++){
        NSDictionary *d=all[i];NSString *name=d[@"id"];
        if([d[@"image"] isKindOfClass:NSString.class]){
            CGImageRef thumb=readImage(d[@"image"],32);
            if(!thumb)return fail([name stringByAppendingString:@": unreadable image"]);
            CGImageRelease(thumb);[titles addObject:d];continue;
        }
        if([d[@"text"] isKindOfClass:NSString.class]){[titles addObject:d];continue;}
        BOOL main=d[@"src"]!=nil,audioOnly=[d[@"audio"] isKindOfClass:NSString.class];
        NSString *path=main?d[@"src"]:(audioOnly?d[@"audio"]:d[@"video"]);
        AVURLAsset *asset=pool[path];
        if(!asset){asset=loadAsset(path);pool[path]=asset;}
        int at=num(d,@"at"),length=num(d,@"frames"),take=main?num(d,@"take"):length,start=num(d,@"start");
        int fi=main?num(d,@"dissolve"):num(d,@"fade");
        int fo=main?(i+1<[p[@"clips"] count]?num(all[i+1],@"dissolve"):0):fi;
        AVAssetTrack *v=[asset tracksWithMediaType:AVMediaTypeVideo].firstObject;
        AVAssetTrack *a=[asset tracksWithMediaType:AVMediaTypeAudio].firstObject;
        AVAssetTrack *primary=audioOnly?a:v;
        if(!primary||!CMTIME_IS_NUMERIC(primary.timeRange.duration))
            return fail([name stringByAppendingString:audioOnly?@": missing audio":@": missing video"]);
        CMTimeRange segment=R(start,take);
        CMTime limit=CMTimeRangeGetEnd(primary.timeRange);
        if(CMTimeCompare(CMTimeRangeGetEnd(segment),limit)>0){
            double over=CMTimeGetSeconds(CMTimeSubtract(CMTimeRangeGetEnd(segment),limit));
            if(over>.0001||CMTimeCompare(segment.start,limit)>=0)return fail([NSString stringWithFormat:@"%@: source ends at %.6fs, requested %.6fs",name,CMTimeGetSeconds(limit),(double)(start+take)/fps]);
            segment.duration=CMTimeSubtract(limit,segment.start);
        }
        NSError *err=nil;
        if(!audioOnly){
            // An explicit last-frame instruction prevents AVFoundation from folding repeated samples.
            if((double)v.nominalFrameRate*take<fps*(double)length-.001)
                [cuts addObject:@(at+length-1)];
            if(v.naturalSize.width<=0||v.naturalSize.height<=0)return fail(@"invalid track dimensions");
            AVMutableCompositionTrack *vt=[movie addMutableTrackWithMediaType:AVMediaTypeVideo preferredTrackID:kCMPersistentTrackID_Invalid];
            if(!vt||![vt insertTimeRange:segment ofTrack:v atTime:T(at) error:&err])return fail(err.localizedDescription?:@"video insert failed");
            if(CMTimeCompare(segment.duration,T(length))) [vt scaleTimeRange:CMTimeRangeMake(T(at),segment.duration) toDuration:T(length)];
            CGRect r=main?(CGRect){CGPointZero,canvas}:box(d[@"rect"],canvas);
            CGAffineTransform t0=fit(v,r,d[@"from"],!main),t1=fit(v,r,d[@"to"],!main);
            if(!main&&[d[@"end_rect"] isKindOfClass:NSArray.class])t1=fit(v,box(d[@"end_rect"],canvas),nil,YES);
            if([d[@"mirror"] boolValue]){
                CGAffineTransform mirror=CGAffineTransformMake(-1,0,0,1,canvas.width,0);
                t0=CGAffineTransformConcat(t0,mirror);t1=CGAffineTransformConcat(t1,mirror);
            }
            // On macOS 27, identity transforms can bypass compositing and leave
            // a white video layer under Core Animation. Force a compositing pass
            // with a subpixel translation below the sampler's precision.
            if(overlays && main){
                if(CGAffineTransformIsIdentity(t0)) t0.tx=1./65536;
                if(CGAffineTransformIsIdentity(t1)) t1.tx=1./65536;
            }
            AVMutableVideoCompositionLayerInstruction *li=[AVMutableVideoCompositionLayerInstruction videoCompositionLayerInstructionWithAssetTrack:vt];
            [li setTransformRampFromStartTransform:t0 toEndTransform:t1 timeRange:R(at,length)];
            // One alpha ramp, over an opaque lower clip. Fading both causes a dark dip.
            if(fi)[li setOpacityRampFromStartOpacity:0 toEndOpacity:1 timeRange:R(at,fi)];
            if(fo&&!main)[li setOpacityRampFromStartOpacity:1 toEndOpacity:0 timeRange:R(at+length-fo,fo)];
            [visual addObject:@{@"a":@(at),@"b":@(at+length),@"li":li}];
            [cuts addObject:@(at)];[cuts addObject:@(at+length)];
        }
        float gain=[d[@"gain"] floatValue];
        if(a&&(main||audioOnly)&&gain>0){
            CMTimeRange ar=CMTimeRangeGetIntersection(segment,a.timeRange);
            if(!CMTIMERANGE_IS_EMPTY(ar)&&CMTIMERANGE_IS_VALID(ar)){
                AVMutableCompositionTrack *au=[movie addMutableTrackWithMediaType:AVMediaTypeAudio preferredTrackID:kCMPersistentTrackID_Invalid];
                CMTime dst=CMTimeAdd(T(at),CMTimeMultiplyByRatio(CMTimeSubtract(ar.start,segment.start),length,take));
                if(!au||![au insertTimeRange:ar ofTrack:a atTime:dst error:&err])return fail(err.localizedDescription?:@"audio insert failed");
                if(length!=take)[au scaleTimeRange:CMTimeRangeMake(dst,ar.duration) toDuration:CMTimeMultiplyByRatio(ar.duration,length,take)];
                AVMutableAudioMixInputParameters *m=[AVMutableAudioMixInputParameters audioMixInputParametersWithTrack:au];
                if(fi)[m setVolumeRampFromStartVolume:0 toEndVolume:gain timeRange:R(at,fi)];
                else [m setVolume:gain atTime:T(at)];
                if(fo)[m setVolumeRampFromStartVolume:gain toEndVolume:0 timeRange:R(at+length-fo,fo)];
                [mix addObject:m];
            }else if(audioOnly)return fail([name stringByAppendingString:@": empty audio range"]);
        }
    }
    if(!request[@"out"])return @{@"ok":@YES};
    AVMutableVideoComposition *video=[AVMutableVideoComposition videoComposition];
    video.colorPrimaries=AVVideoColorPrimaries_ITU_R_709_2;video.colorTransferFunction=AVVideoTransferFunction_ITU_R_709_2;video.colorYCbCrMatrix=AVVideoYCbCrMatrix_ITU_R_709_2;
    video.renderSize=canvas;video.frameDuration=T(1);video.sourceTrackIDForFrameTiming=kCMPersistentTrackID_Invalid;
    NSArray *boundaries=[cuts.allObjects sortedArrayUsingSelector:@selector(compare:)];
    NSMutableArray *instructions=[NSMutableArray array];
    for(NSUInteger j=1;j<boundaries.count;j++){
        int lo=[boundaries[j-1] intValue],hi=[boundaries[j] intValue];
        AVMutableVideoCompositionInstruction *part=[AVMutableVideoCompositionInstruction videoCompositionInstruction];
        part.timeRange=R(lo,hi-lo);
        NSMutableArray *active=[NSMutableArray array];
        for(NSDictionary *d in [visual reverseObjectEnumerator])
            if(num(d,@"a")<=lo&&num(d,@"b")>=hi)[active addObject:d[@"li"]];
        part.layerInstructions=active;
        [instructions addObject:part];
    }
    video.instructions=instructions;

    if(titles.count){
        [CATransaction begin];[CATransaction setDisableActions:YES];
        CALayer *root=[CALayer layer],*base=[CALayer layer];root.frame=base.frame=(CGRect){CGPointZero,canvas};
        [root addSublayer:base];
        for(NSDictionary *d in titles){CALayer *a=title(d,canvas,fps);if(!a){[CATransaction commit];return fail(@"overlay rasterization failed");}[root addSublayer:a];}
        video.animationTool=[AVVideoCompositionCoreAnimationTool videoCompositionCoreAnimationToolWithPostProcessingAsVideoLayer:base inLayer:root];
        [CATransaction commit];
    }
    NSString *codec=request[@"codec"]?:@"h264";
    NSString *preset=[codec isEqual:@"hevc"]?AVAssetExportPresetHEVCHighestQuality:AVAssetExportPresetHighestQuality;
    AVAssetExportSession *s=[[AVAssetExportSession alloc] initWithAsset:movie presetName:preset];
    if(!s||![s.supportedFileTypes containsObject:AVFileTypeMPEG4])return fail(@"MP4 export unavailable");
    s.outputURL=[NSURL fileURLWithPath:request[@"out"]];s.outputFileType=AVFileTypeMPEG4;
    int first=num(request,@"start"),count=num(request,@"length");
    s.videoComposition=video;s.timeRange=R(first,count);
    if(mix.count){AVMutableAudioMix *am=[AVMutableAudioMix audioMix];am.inputParameters=mix;s.audioMix=am;}
    dispatch_semaphore_t done=dispatch_semaphore_create(0);
    [s exportAsynchronouslyWithCompletionHandler:^{dispatch_semaphore_signal(done);}];
    dispatch_semaphore_wait(done,DISPATCH_TIME_FOREVER);
    if(s.status!=AVAssetExportSessionStatusCompleted){
        return fail([NSString stringWithFormat:@"%@ %@",s.error,s.error.userInfo[NSUnderlyingErrorKey]?:@""]);
    }
    NSDictionary *info=metadata(loadAsset(request[@"out"]));
    if(![info[@"video_codec"] isEqual:codec]||![info[@"video"] boolValue]||[info[@"width"] intValue]!=canvas.width||[info[@"height"] intValue]!=canvas.height||
       fabs([info[@"seconds"] doubleValue]-(double)count/fps)>0.5/fps|| (count==n&&mix.count&&![info[@"audio"] boolValue]))
        return fail([NSString stringWithFormat:@"unexpected export metadata: %@",info]);
    return info;
}
char *fc_native(const char *input){
    @autoreleasepool{
        @try{
            NSDictionary *req=[NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:input length:strlen(input)] options:0 error:nil];
            NSDictionary *out=work(req);
            NSData *data=[NSJSONSerialization dataWithJSONObject:out options:0 error:nil];
            if(!data)return NULL;
            return strndup(data.bytes,data.length);
        }@catch(NSException *ex){
            NSData *data=[NSJSONSerialization dataWithJSONObject:fail(ex.reason) options:0 error:nil];
            return strndup(data.bytes,data.length);
        }
    }
}
