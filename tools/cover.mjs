// Rebuild the README graphic on Apple Silicon after rendering demo/alibi.mp4.
// Requires the release CLI, ffmpeg, rsvg-convert, Menlo and Helvetica Neue.
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
process.chdir(fileURLToPath(new URL('..',import.meta.url)));
const qut=(...args)=>JSON.parse(execFileSync('target/release/qut',args)).data;
const info=qut('doctor'), {plan}=qut('compile','demo/alibi.json');
const movie='demo/alibi.mp4';
const decode=(...args)=>execFileSync('ffmpeg',['-v','error','-i',movie,...args,'-']);
const pcm=decode('-vn','-ac','1','-ar','12000','-f','s16le');
const ink='#0a0e12', white='#f4f8f6', green='#94f5a8', cyan='#7bdeed', blue='#91adff', violet='#c4a5ff', orange='#ffbd8a', muted='#a4b2bf';
const colors=[green,cyan,blue,violet,orange];
let svg='<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1600" height="962">';
svg+='<defs><pattern id="dots" width="28" height="28" patternUnits="userSpaceOnUse"><circle cx="2" cy="2" r="1.1" fill="#21282e"/></pattern></defs>';
const rect=(x,y,w,h,fill,r=0,stroke='none')=>svg+='<rect x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" rx="'+r+'" fill="'+fill+'" stroke="'+stroke+'" stroke-width="2"/>';
const path=(d,fill,stroke='none',width=1)=>svg+='<path d="'+d+'" fill="'+fill+'" stroke="'+stroke+'" stroke-width="'+width+'"/>';
const text=(x,y,s,size=22,color=white,weight=700,anchor='start',font='Menlo')=>svg+='<text x="'+x+'" y="'+y+'" font-family="'+font+'" font-weight="'+weight+'" font-size="'+size+'" fill="'+color+'" text-anchor="'+anchor+'">'+s+'</text>';
function panel(x,y,w,h,title,c){
  rect(x,y,w,h,'#10161c',14,c);
  rect(x+16,y-14,title.length*12.1+23,30,ink);
  text(x+27,y+7,title,20,c);
}
rect(0,0,1600,962,ink);
rect(0,0,1600,962,'url(#dots)');
text(40,89,'QUT',80,white,900,'start','Helvetica Neue');
rect(226,32,16,57,green,1);
text(274,60,'HEADLESS VIDEO EDITING FOR AI AGENTS',30);
text(275,90,'RUST CLI    /    JSON TIMELINES    /    LOCAL STUDIO',20,green);
text(1554,58,'v'+info.version,25,white,700,'end');
text(1554,89,'APPLE SILICON BUILD',18,muted,700,'end');
const stats=[
  [40,290,Math.round(info.binary_bytes/1000)+' KB BINARY'],
  [290,630,(info.web.with_web_bytes/1e6).toFixed(2)+' MB WITH WEB'],
  [630,868,'4K EXPORT'],
  [868,1152,'H.264 + HEVC'],
  [1152,1540,'macOS / WINDOWS / LINUX']
];
stats.forEach(([a,b,label],i)=>{
  path('M'+a+' 124H'+b+'l16 24 -16 24H'+a+(i?'l16 -24':'')+'Z',i===4?'#252e3c':colors[i]);
  text((a+b)/2+9,156,label,23,i===4?white:ink,700,'middle');
});
panel(42,216,576,280,'01 / ALIBI.JSON   ·   SHOT 02',cyan);
const code=[
  ['{',white],
  ['"id": "reach",',green],
  ['"src": "take.mp4",',white],
  ['"start": 42, "take": 24,',white],
  ['"frames": 36,',cyan],
  ['"from": [1.34, 0.53, 0.5],',violet],
  ['"to": [1.6, 0.62, 0.55]',violet],
  ['}',white]
];
code.forEach(([line,c],i)=>{
  text(66,253+30*i,'0'+(i+1),19,'#657382',400);
  text(i===0||i===7?116:148,253+30*i,line,24,c);
});
panel(42,530,576,194,'02 / AGENT CLI',green);
['qut compile alibi.json','qut preview alibi.json reach shot.mp4','qut render alibi.json film.mp4'].forEach((cmd,i)=>{
  text(64,579+42*i,'$',21,green);
  text(94,579+42*i,cmd,21,white,500);
});
text(64,701,'OK   1280 x 720   /   30 FPS   /   AAC',20,green);
panel(648,216,910,508,'03 / RENDERED FRAMES',blue);
text(1534,252,'THE ALIBI     /     00:07.00',19,muted,700,'end');
[19,65,94,125,178].forEach((f,i)=>{
  if(i===3)return;
  const x=669+(i%2 || i===4?441:0),y=i<2?269:493;
  const frame=decode('-ss',String(f/plan.fps),'-frames:v','1','-vf','scale=840:-2','-f','image2pipe','-c:v','png');
  svg+='<clipPath id="f'+f+'"><rect x="'+x+'" y="'+y+'" width="426" height="208" rx="8"/></clipPath>';
  svg+='<image x="'+x+'" y="'+y+'" width="426" height="208" preserveAspectRatio="xMidYMid slice" clip-path="url(#f'+f+')" xlink:href="data:image/png;base64,'+frame.toString('base64')+'"/>';
  const labelX = x + (i===1||i===2?258:10);
  rect(labelX,y+10,158,31,ink,5);
  text(labelX+10,y+32,String(f).padStart(3,'0')+' / '+plan.clips[i].id.toUpperCase(),18,colors[i]);
});
const left=106, width=1452, pos=f=>left+width*f/plan.frames;
text(42,778,'04 / CUT LIST',20,green);
text(1556,778,plan.clips.length+' SHOTS     /     '+plan.frames+' FRAMES     /     AUDIO MIX',19,muted,700,'end');
text(42,837,'V1',21,muted);
text(42,904,'MIX',21,muted);
for(const [i,c] of plan.clips.entries()){
  const x=pos(c.at), w=pos(c.frames)-left-4;
  rect(x,803,w,50,colors[i],5);
  text(x+15,836,c.id.toUpperCase(),22,ink);
  text(x+w-15,836,c.frames+'f',20,ink,500,'end');
}
rect(left,861,width-4,66,'#112924',6);
let waveform='';
for(let i=0;i<width-4;i+=4){
  const index=x=>Math.floor(x/(width-4)*pcm.length/2);
  let peak=0;
  for(let k=index(i);k<index(i+4);k++)peak=Math.max(peak,Math.abs(pcm.readInt16LE(k*2)));
  const h=1+Math.round(28*Math.sqrt(peak/32768));
  waveform+='M'+(left+i+2)+' '+(894-h)+'v'+2*h;
}
path(waveform,'none',green,2.5);
const head=pos(94);
path('M'+head+' 798V936','none',white,3);
path('M'+head+' 810l-11 -13v-10h22v10Z',white);
execFileSync('rsvg-convert',['-o','docs/qut.png'],{input:svg+'</svg>'});
