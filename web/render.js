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
  const item={input,video,audio,info:{seconds,width,height,source_fps:fps,audio:!!audio,video:!!video}};
  assets.set(url,item);
  return item;
}
