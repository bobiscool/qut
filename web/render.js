// Qut Web. One isolated local job; no filesystem paths or external network access.
import {
  Input, ALL_FORMATS, UrlSource, CanvasSink, AudioBufferSink, Output, BufferTarget,
  Mp4OutputFormat, CanvasSource, AudioBufferSource, canEncodeVideo
} from "mediabunny";
import {registerAacEncoder} from "@mediabunny/aac-encoder";
const assets=new Map();
const clamp=(x,min=0,max=1)=>Math.max(min,Math.min(max,x));
const lerp=(a,b,u)=>a.map((v,i)=>v+(b[i]-v)*u);
const source=c=>c.src||c.video||c.audio;
const time=(c,frame)=>(frame-c.at)/c.frames;
const within=(c,f)=>f>=c.at&&f<c.at+c.frames;
const rate=48000;
async function upload(bytes){
  const r=await fetch('output',{method:'POST',body:bytes});
  if(!r.ok)throw Error('could not write output');
}
async function media(url){
  if(assets.has(url))return assets.get(url);
  const input=new Input({formats:ALL_FORMATS, source:new UrlSource(new URL(url,location.href),{
    getRetryDelay:()=>null,maxCacheSize:8*1024*1024
  })});
  const video=await input.getPrimaryVideoTrack(), audio=await input.getPrimaryAudioTrack();
  if(!video&&!audio)throw Error('unsupported media');
  const [width,height,fps]=video?[await video.getDisplayWidth(),await video.getDisplayHeight(),
    (await video.computePacketStats(120)).averagePacketRate]:[0,0,0];
  const seconds=await (video||audio).computeDuration();
  const vc=await video?.getCodec(),ac=await audio?.getCodec();
  const video_codec=vc==='avc'?'h264':vc??null, audio_codec=ac??null;
  const item={input,video,audio,info:{video_codec,audio_codec,seconds,width,height,source_fps:fps,audio:!!audio,video:!!video}};
  assets.set(url,item);
  return item;
}
// Match the native analyser: 20 ms RMS windows on the source presentation clock.
// At 20 minutes the activity string still fits the local 64 KiB reply limit.
async function activity(url,power){
  const {video,audio,info}=await media(url);
  if(!video||!audio)throw Error("roughcut requires video and audio");
  if(!(info.seconds>0&&info.seconds<=1200))throw Error("roughcut needs a video of up to 20 minutes");
  if(!await audio.canDecode())throw Error("cannot decode audio");
  const n=Math.ceil(info.seconds*50),sum=new Float64Array(n),count=new Uint32Array(n);
  for await(const {timestamp,buffer} of new AudioBufferSink(audio).buffers(0,info.seconds)){
    for(let ch=0;ch<buffer.numberOfChannels;ch++){
      const pcm=buffer.getChannelData(ch);
      for(let i=0;i<pcm.length;i++){
        const t=timestamp+i/buffer.sampleRate;
        if(t<0||t>=info.seconds)continue;
        const bin=Math.floor(t*50);
        sum[bin]+=pcm[i]*pcm[i];
        count[bin]++;
      }
    }
  }
  const activity=Array.from(sum,(x,i)=>count[i]&&x>=power*count[i]?'1':'0').join('');
  return {...info,activity};
}
async function sheet(url){
  const {video,info}=await media(url);
  if(!video)throw Error("sheet requires a video");
  const k=400/Math.max(info.width,info.height);
  const w=Math.round(info.width*k),h=Math.round(info.height*k);
  const canvas=new OffscreenCanvas(w*3,h*3),ctx=canvas.getContext('2d');
  const sink=new CanvasSink(video,{width:w,height:h,fit:"fill",poolSize:1});
  const seconds=[];
  for(let i=0;i<9;i++){
    const pic=await sink.getCanvas((2*i+1)/18*info.seconds);
    if(!pic)throw Error("no image at requested timestamp");
    ctx.drawImage(pic.canvas,i%3*w,Math.floor(i/3)*h);
    seconds.push(pic.timestamp);
  }
  await upload(await canvas.convertToBlob({type:'image/jpeg',quality:.9}));
  return {seconds};
}
async function prepare(plan){
  for(const c of [...plan.clips,...plan.layers]){
    try{
      if(c.text)continue;
      if(c.image){c.bitmap=await createImageBitmap(await (await fetch(c.image)).blob());continue;}
      const item=await media(source(c));
      const track=c.audio?item.audio:item.video;
      if(!track)throw Error(c.audio?'missing audio':'missing video');
      if(!await track.canDecode())throw Error("cannot decode "+(c.audio?item.info.audio_codec:item.info.video_codec));
      if(c.src&&c.gain&&item.audio&&!await item.audio.canDecode())throw Error("cannot decode "+item.info.audio_codec+" audio");
      const end=(c.start+(c.take??c.frames))/plan.fps;
      if(end>await track.computeDuration()+.0001)throw Error("source range out of bounds");
      c.info=item;
    }catch(e){throw Error(c.id+' · '+e.message);}
  }
}
function fade(local,len,fi,fo){
  return Math.min(fi?clamp(local/fi):1,fo?clamp((len-local)/fo):1);
}
function camera(pic,cam,w,h){
  const [zoom,x,y]=cam,scale=zoom*Math.max(w/pic.width,h/pic.height);
  const a=pic.width*scale,b=pic.height*scale;
  return [clamp(w/2-a*x,w-a,0),clamp(h/2-b*y,h-b,0),a,b];
}
function contain(pic,[x,y,w,h]){
  const k=Math.min(w/pic.width,h/pic.height),a=pic.width*k,b=pic.height*k;
  return [x+(w-a)/2,y+(h-b)/2,a,b];
}
function label(ctx,c,[x,y,w,h]){
  if(c.background){ctx.fillStyle='#'+c.background;ctx.fillRect(x,y,w,h);}
  const lines=c.text.split('\n');
  const size=c.size||36;
  const font='px "PingFang SC","Microsoft YaHei","Noto Sans CJK SC",sans-serif';
  ctx.font='600 '+size+font;
  const max=lines.reduce((m,line)=>Math.max(m,ctx.measureText(line).width),1);
  const fit=size*Math.min(1,w/(max+4),h/(size*1.35*lines.length));
  ctx.font='600 '+fit+font;
  ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillStyle='#'+(c.color||'ffffff');
  for(let i=0;i<lines.length;i++)ctx.fillText(lines[i],x+w/2,y+h/2+(i-(lines.length-1)/2)*fit*1.35);
}
async function frameOf(c,f,first,last,fps){
  if(!c.iterator){
    const start=Math.max(first,c.at),end=Math.min(last,c.at+c.frames);
    const stamps=function*(){
      for(let n=start;n<end;n++){
        const position=c.freeze?0:(n-c.at)*(c.take??c.frames)/c.frames;
        yield (c.start+position)/fps+1e-7;
      }
    };
    c.iterator=new CanvasSink(c.info.video,{poolSize:2,alpha:!!c.video}).canvasesAtTimestamps(stamps());
  }
  const pic=(await c.iterator.next()).value;
  if(!pic)throw Error(c.id+' · cannot decode frame '+f);
  if(f+1>=Math.min(last,c.at+c.frames))await c.iterator.return();
  return pic.canvas;
}
async function paint(ctx,p,f,first,last){
  const {width:w,height:h,fps}=p;
  ctx.fillStyle='#000';ctx.fillRect(0,0,w,h);
  for(const c of p.clips)if(within(c,f)){
    const pic=await frameOf(c,f,first,last,fps);
    const rect=lerp(camera(pic,c.from,w,h),camera(pic,c.to,w,h),time(c,f));
    ctx.save();
    if(c.mirror){ctx.translate(w,0);ctx.scale(-1,1);}
    ctx.globalAlpha=fade(f-c.at,c.frames,c.dissolve,0);
    ctx.drawImage(pic,...rect);ctx.restore();
  }
  for(const c of p.visual)if(within(c,f)){
    ctx.save();
    ctx.globalAlpha=fade(f-c.at,c.frames,c.fade,c.fade);
    const rect=lerp(c.rect,c.end_rect??c.rect,time(c,f)).map((n,i)=>n*(i%2?h:w));
    if(c.text)label(ctx,c,rect);
    else{
      const pic=c.bitmap||await frameOf(c,f,first,last,fps);
      ctx.drawImage(pic,...contain(pic,rect));
    }
    ctx.restore();
  }
}
// Decode only the requested source ranges. Use a single 48 kHz sample clock for all tracks.
async function mix(p,first,last){
  const fps=p.fps, length=Math.round((last-first)*rate/fps);
  const layers=[...p.clips,...p.layers.filter(c=>c.audio)].filter(c=>c.info?.audio&&c.gain&&c.at<last&&c.at+c.frames>first);
  if(!layers.length)return;
  if(length>rate*1200)throw Error("web audio mix exceeds 20 minutes; split this edit");
  const output=new AudioBuffer({length,sampleRate:rate,numberOfChannels:2});
  for(const c of layers){
    const speed=(c.take??c.frames)/c.frames;
    const clipStart=(c.at-first)/fps, trim=c.start/fps;
    const t0=trim+Math.max(0,-clipStart)*speed, t1=trim+(Math.min(last,c.at+c.frames)-c.at)*speed/fps;
    const fi=c.audio?c.fade:c.dissolve,fo=c.audio?c.fade:p.clips[p.clips.indexOf(c)+1]?.dissolve||0;
    const sink=new AudioBufferSink(c.info.audio);
    for await(const {buffer,timestamp,duration} of sink.buffers(t0,t1)){
      const lo=clamp(Math.round((clipStart+(Math.max(t0,timestamp)-trim)/speed)*rate),0,length);
      const hi=clamp(Math.round((clipStart+(Math.min(t1,timestamp+duration)-trim)/speed)*rate),0,length);
      for(let ch=0;ch<2;ch++){
        const samples=buffer.getChannelData(Math.min(ch,buffer.numberOfChannels-1)),dest=output.getChannelData(ch);
        for(let i=lo;i<hi;i++){
          const local=i/rate-clipStart;
          const pos=clamp((trim+local*speed-timestamp)*buffer.sampleRate,0,samples.length-1);
          const a=Math.floor(pos),u=pos-a;
          dest[i]+=c.gain*fade(local*fps,c.frames,fi,fo)*(samples[a]+u*(samples[Math.min(a+1,samples.length-1)]-samples[a]));
        }
      }
    }
  }
  return output;
}
async function capability(width,height,frameRate){
  registerAacEncoder();
  const config={width,height,frameRate,bitrate:clamp(Math.round(width*height*frameRate*.16),1200000,64000000)};
  const supports=codec=>canEncodeVideo(codec,config).catch(()=>false);
  return {avc:await supports('avc'),hevc:await supports('hevc'),aac:'wasm',video_decoder:!!globalThis.VideoDecoder,config};
}
async function run(job){
  if(job.doctor)return capability(1280,720,30);
  if(job.power)return activity(job.src,job.power);
  if(job.sheet)return sheet(job.src);
  if(job.src)return (await media(job.src)).info;
  const {plan:p,start:first,length}=job,last=first+length;
  await prepare(p);
  if(!job.out)return {valid:true};
  const {width,height,fps}=p;
  const caps=await capability(width,height,fps);
  const codec=job.codec==='hevc'?'hevc':'avc';
  if(!caps[codec])throw Error('No WebCodecs '+job.codec+' encoder for '+width+'x'+height+' at '+fps+' fps. Try another browser or output codec.');
  const canvas=new OffscreenCanvas(width,height),ctx=canvas.getContext('2d',{alpha:false});
  const target=new BufferTarget(),out=new Output({format:new Mp4OutputFormat(),target});
  const video=new CanvasSource(canvas,{codec,bitrate:caps.config.bitrate,keyFrameInterval:1});
  out.addVideoTrack(video,{frameRate:fps});
  const pcm=await mix(p,first,last);
  // Fixed AAC-LC backend across platforms. Trim its one-packet priming delay via an MP4 edit list.
  const audio=pcm&&new AudioBufferSource({codec:'aac',bitrate:160000},{startTimestamp:-1024/rate});
  if(audio)out.addAudioTrack(audio);
  p.visual=p.layers.filter(c=>!c.audio).sort((a,b)=>Number(!!b.video)-Number(!!a.video));
  await out.start();
  const audioTask=audio?audio.add(pcm).then(()=>audio.close()):Promise.resolve();
  await Promise.all([audioTask,(async()=>{
    for(let f=first;f<last;f++){
      await paint(ctx,p,f,first,last);
      await video.add((f-first)/fps,1/fps);
    }
    video.close();
  })()]);
  await out.finalize();
  await upload(target.buffer);
  return {video:true,audio:!!pcm,video_codec:job.codec,audio_codec:pcm?'aac':null,aac:pcm?caps.aac:null,width,height,source_fps:fps,seconds:length/fps};
}
async function finish(x){await fetch('done',{method:'POST',body:JSON.stringify(x)})}
fetch('job').then(r=>r.json()).then(run).then(finish).catch(e=>finish({error:e.message||String(e)}));
