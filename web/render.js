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
