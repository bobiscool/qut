// Rebuild the README graphic on Apple Silicon after rendering demo/alibi.mp4.
// Requires the release CLI, ffmpeg, rsvg-convert, Menlo and Helvetica Neue.
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
process.chdir(fileURLToPath(new URL('..',import.meta.url)));
const qut=(...args)=>JSON.parse(execFileSync('target/release/qut',args)).data;
const {plan}=qut('compile','demo/alibi.json');
const movie='demo/alibi.mp4';
const decode=(...args)=>execFileSync('ffmpeg',['-v','error','-i',movie,...args,'-']);
const pcm=decode('-vn','-ac','1','-ar','12000','-f','s16le');
const ink='#231d30', paper='#fff1d7', accent='#ff5236';
let svg='<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1600" height="808">';
const rect=(x,y,w,h,fill,r=0,stroke='none')=>svg+='<rect x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" rx="'+r+'" fill="'+fill+'" stroke="'+stroke+'" stroke-width="2"/>';
const path=(d,fill,stroke='none',width=1)=>svg+='<path d="'+d+'" fill="'+fill+'" stroke="'+stroke+'" stroke-width="'+width+'"/>';
const text=(x,y,s,size=22,color=ink,weight=700,anchor='start',font='Menlo')=>svg+='<text x="'+x+'" y="'+y+'" font-family="'+font+'" font-weight="'+weight+'" font-size="'+size+'" fill="'+color+'" text-anchor="'+anchor+'">'+s+'</text>';

// The same diagonal runs through the wordmark, the picture cut and the playhead.
rect(0,0,1600,808,paper);
const frame=(f,x,y,w,h,shape)=>{
  const bytes=decode('-ss',String(f/plan.fps),'-frames:v','1','-f','image2pipe','-c:v','png');
  svg+='<clipPath id="take'+f+'"><path d="'+shape+'"/></clipPath>';
  svg+='<image x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" preserveAspectRatio="xMidYMid slice" clip-path="url(#take'+f+')" xlink:href="data:image/png;base64,'+bytes.toString('base64')+'"/>';
};
frame(94,561,0,1039,646,'M1180 0H1600V646H1100Z');
frame(19,624,0,968,648,'M820 0H1292L1136 646H664Z');
path('M1280 0h16l-156 646h-16Z',paper);
path('M811 0h18L673 646h-18Z',accent);
text(65,76,'01    /    AI-NATIVE VIDEO EDITING',25);
path('M603 55h24l-6 25h-24Z',accent);
path('M634 55h24l-6 25h-24Z',ink);
// A cut-out Q, followed by a continuous rounded u and t.
svg+='<g transform="translate(60 153) scale(.88)">';
svg+='<circle cx="142" cy="142" r="106" stroke="'+ink+'" stroke-width="71" fill="none"/>';
path('M139 169H215L290 302H212Z',accent);
path('M305 73H374V186C374 236 446 235 446 181V73H515V275H449V251C410 306 305 290 305 193Z',ink);
path('M556 22H624V73H675V128H624V198Q624 224 649 224H675V277H631Q556 277 556 203V128H531V73H556Z',ink);
svg+='</g>';
text(66,521,'Cut by intent.',67,ink,700,'start','Helvetica Neue');
text(69,582,'One binary. Every edit in JSON.',30,ink,500,'start','Helvetica Neue');
rect(0,646,1600,162,ink);
const x=f=>54+1492*f/plan.frames;
const head=x(plan.clips[2].at);
for(const [i,c] of plan.clips.entries()){
  const px=x(c.at);
  rect(px,679,2,96,'#665569');
  text(px+14,705,'0'+(i+1)+'  '+c.id.toUpperCase(),20,i===2?accent:paper);
}
let wave='';
for(let k=0;k<1492;k+=4){
  const index=n=>Math.floor(n/1492*pcm.length/2);
  let peak=0;
  for(let j=index(k);j<index(k+4);j++)peak=Math.max(peak,Math.abs(pcm.readInt16LE(j*2)));
  const h=1+Math.round(29*Math.sqrt(peak/32768));
  wave+='M'+(56+k)+' '+(749-h)+'v'+2*h;
}
path(wave,'none',paper,2);
path('M'+head+' 667V796','none',accent,4);
path('M'+(head-11)+' 662h22v12l-11 10 -11 -10Z',accent);
text(1546,705, plan.frames+'F  /  '+plan.fps+' FPS',20,paper,400,'end');
execFileSync('rsvg-convert',['-o','docs/qut.png'],{input:svg+'</svg>'});
