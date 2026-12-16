// Build the README poster from Qut's actual shot and layer timings.
// See docs/0.3.md for the source fixtures and the clean picture render.
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';

process.chdir(fileURLToPath(new URL('..',import.meta.url)));
const run=(cmd,args,options={})=>execFileSync(cmd,args,{maxBuffer:16<<20,...options});
const qut=(...args)=>JSON.parse(run(process.env.QUT_BIN || 'target/release/qut',args)).data;
const compile=project=>qut('compile',project).plan;
const plan=compile('demo/alibi-10.json');
const clean=compile('demo/alibi.json');
const movie='demo/alibi.mp4';
const info=qut('probe',movie);
const {fps,frames,clips,layers}=plan;
const cursor=94;
assert.deepEqual(clips,clean.clips,'The clean master must use the same cuts');
assert.equal(Math.round(info.seconds*fps),frames);
assert.equal(info.width,plan.width);
assert.equal(info.height,plan.height);
assert.equal(clean.fps,fps);

// Pack by media kind and first available row, as in src/review.html.
const tracks=[clips];
for (const test of [l=>l.video||l.image,l=>l.text,l=>l.audio]) {
  const rows=[];
  for (const l of layers.filter(test).sort((a,b)=>a.at-b.at)) {
    const row=rows.find(r=>r.at(-1).at+r.at(-1).frames<=l.at);
    if(row) row.push(l); else rows.push([l]);
  }
  tracks.push(...rows);
}
const names=[
  ['V1','Picture','glance','#ff966a',108],
  ['V2','Replay','wide','#ffa581',72],
  ['V3','Focus','cup','#f68f9a',54],
  ['T1','Titles','title','#ffaf64',54],
  ['T2','Captions','claim','#ffda83',54],
  ['A1','Score','piano','#7be4be',59],
  ['A2','City','city','#5bdbd9',59],
  ['A3','Pulse','pulse','#7bc6ff',59],
  ['A4','Foley','blink','#afa7ff',59],
  ['A5','Sweeps','push','#e59bea',59],
];
assert.deepEqual(tracks.map(row=>row[0].id),names.map(n=>n[2]));
assert(tracks.every(row=>row.some(l=>l.at<=cursor && cursor<l.at+l.frames)),
  'Place the playhead inside every track');

const W=1800,H=1354,hero=444,left=267,right=1756,span=right-left;
const ink='#221c30',paper='#fff1d7',orange='#ff5236',bg='#171620';
const pos=f=>left+span*f/frames;
const clock=f=>[0,Math.floor(f/fps/60),Math.floor(f/fps)%60,f%fps]
  .map(n=>String(n).padStart(2,'0')).join(':');
let svg=`<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="${W}" height="${H}">`;
function rect(x,y,w,h,fill,r=0,opacity=1) {
  svg+=`<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${fill}" rx="${r}" opacity="${opacity}"/>`;
}
function path(d,fill,stroke='none',width=1,opacity=1) {
  svg+=`<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${width}" opacity="${opacity}"/>`;
}
function text(x,y,s,size,color=paper,weight=700,anchor='start',font='Menlo') {
  const escaped=String(s).replaceAll('&','&amp;').replaceAll('<','&lt;');
  svg+=`<text x="${x}" y="${y}" font-family="${font}" font-size="${size}" font-weight="${weight}" fill="${color}" text-anchor="${anchor}">${escaped}</text>`;
}
const sans=(x,y,s,size,color=paper)=>text(x,y,s,size,color,700,'start','Helvetica Neue');
let masks=0;
function mask(d,draw) {
  const id='mask'+(++masks);
  svg+=`<defs><clipPath id="${id}">${d}</clipPath></defs><g clip-path="url(#${id})">`;
  draw();
  svg+='</g>';
}
function picture(src,f,x,y,w,h,small=false,align="xMidYMid") {
  const bytes=run('ffmpeg',['-v','error','-ss',String(f/fps),'-i',src,'-frames:v','1',
    ...(small?['-vf','scale=288:162:flags=lanczos']:[]),'-f','image2pipe','-c:v','png','-']);
  assert(bytes.length,`Missing frame ${f} in ${src}`);
  svg+=`<image x="${x}" y="${y}" width="${w}" height="${h}" preserveAspectRatio="${align} slice" xlink:href="data:image/png;base64,${bytes.toString('base64')}"/>`;
}

// The wordmark, picture seams and playhead share the same orange accent.
rect(0,0,W,H,bg);
rect(0,0,W,hero,paper);
mask('<path d="M1300 0H1800V444H1170Z"/>',()=>picture(movie,cursor,521,-172,1312,738));
mask('<path d="M713 0H1335L1227 444H605Z"/>',()=>picture(movie,19,604,-19,1008,567));
path('M1326 0h14l-108 444h-14Z',paper);
path('M710 0h16L618 444H602Z',orange);
path('M63 46h19l-6 24H57ZM89 46h19l-6 24H83Z',orange);
text(126,68,'AI-NATIVE VIDEO EDITING',26,ink);
svg+='<g transform="translate(54 106) scale(.67)">';
svg+=`<circle cx="142" cy="142" r="106" stroke="${ink}" stroke-width="71" fill="none"/>`;
path('M139 169H215L290 302H212Z',orange);
path('M305 73H374V186C374 236 446 235 446 181V73H515V275H449V251C410 306 305 290 305 193Z',ink);
path('M556 22H624V73H675V128H624V198Q624 224 649 224H675V277H631Q556 277 556 203V128H531V73H556Z',ink);
svg+='</g>';
sans(56,389,'Cut by intent.',62,ink);

// Sequence header, frame ruler and guides.
rect(0,hero,W,82,'#24212f');
path('M49 482h37v24H49ZM49 477l-2-10 36-7 2 10Z','none',paper,3);
path('M59 465l8 8m5-11 7 9M58 482l-6 9m20-9-6 9m20-9-6 9M49 491h37','none',paper,3);
text(108,496,'THE ALIBI',32);
rect(337,463,2,43,'#52495b');
text(380,494,tracks.length+' TRACKS',26,'#ff895d');
text(568,494,clips.length+' SHOTS',26);
text(723,494,fps+' FPS',26);
text(863,494,plan.width+' × '+plan.height,26,'#c4bfce',400);
text(right-244,495,clock(cursor),30,'#ff815d',700,'end');
text(right,495,'/ '+clock(frames),28,'#d8d4df',400,'end');
const top=594,gap=9;
const bottom=top+names.reduce((acc,n)=>acc+n[4]+gap,0)-gap;
const muted='#aba6b8';
text(46,570,'TIMELINE',24,muted);
for(let f=0;f<=frames;f+=fps/5) {
  const x=pos(f);
  const major=f%fps===0;
  rect(x-1,major?568:576,2,major?15:7,major?'#aaa5b6':'#656075');
  if(major)text(x,558,String(f/fps).padStart(2,'0')+'s',21,muted,400,
    f===0?'start':f===frames?'end':'middle');
}

function film(item,x,y,w,h,main) {
  const active=main && item.at<=cursor && cursor<item.at+item.frames;
  const n=Math.max(2,Math.round(w/(h*1.42)));
  const width=w/n;
  mask(`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="7"/>`,()=>{
    for(let i=0;i<n;i++) {
      const selected=active && i===Math.floor((cursor-item.at)*n/item.frames);
      const f=selected?cursor:(main?item.at:item.start)+Math.floor((i+.5)*item.frames/n);
      picture(main?movie:item.video,f,x+i*width,y,width+.6,h,true,selected?"xMaxYMid":"xMidYMid");
      if(i)rect(x+i*width,y,1.7,h,bg,0,.55);
    }
    const label=item.id.toUpperCase();
    const size=main?22:19;
    const tw=label.length*size*.61+29;
    rect(x,y,tw,size+14,active?'#ff764a':'#1b1727',0,active?1:.92);
    text(x+13,y+size+3,label,size,active?ink:main?paper:'#ffc9a3');
    rect(x,y+h-5,w,5,main?'#ff7853':'#ffb78e');
  });
}

// Measure each actual source interval separately. Normalize by track to
// show low-level detail without losing relative gain between neighboring cues.
const sounds=new Map(),rate=12000;
function peaks(l,w) {
  if(!sounds.has(l.audio)) sounds.set(l.audio,run('ffmpeg',['-v','error','-i',l.audio,
    '-vn','-ac','1','-ar',String(rate),'-f','s16le','-']));
  const pcm=sounds.get(l.audio);
  const start=Math.round(l.start*rate/fps),count=Math.round(l.frames*rate/fps);
  assert((start+count)*2<=pcm.length);
  const n=Math.floor((w-12)/3);
  return Array.from({length:n},(_,i)=>{
    let peak=0;
    for(let j=Math.floor(i*count/n);j<Math.floor((i+1)*count/n);j++){
      const fade=l.fade?Math.min(1,Math.min(j,count-j)*fps/rate/l.fade):1;
      peak=Math.max(peak,Math.abs(pcm.readInt16LE((start+j)*2))*fade*l.gain);
    }
    return peak;
  });
}
function audio(row,y,h,color) {
  const cues=row.map(l=>{
    const w=pos(l.at+l.frames)-pos(l.at)-5;
    return {x:pos(l.at)+2,w,amp:peaks(l,w)};
  });
  const max=Math.max(...cues.flatMap(c=>c.amp));
  assert(max>0);
  for(const {x,w,amp} of cues) {
    rect(x,y,w,h,color,6,.19);
    rect(x,y+5,4,h-10,color,2);
    let wave='';
    for(let i=0;i<amp.length;i++) {
      const half=1+(h/2-6)*Math.pow(amp[i]/max,.57);
      wave+=`M${(x+8+i*3).toFixed(1)} ${(y+h/2-half).toFixed(1)}v${(2*half).toFixed(1)}`;
    }
    path(wave,'none',color,2.15);
  }
}
function focus(l,x,y,w,h,color) {
  rect(x,y,w,h,color,6,.85);
  const mid=y+h/2;
  path(`M${x+15} ${mid-3}v-10h10m10 0h10v10m0 6v10h-10m-10 0h-10v-10`,'none',ink,3);
  const label=l.id.toUpperCase();
  text(x+54,mid+8,label,w<170?19:21,ink);
  const a=x+74+label.length*13,b=x+w-20;
  if(b-a<25)return;
  const dy=l.end_rect[1]>l.rect[1]?6:-6;
  path(`M${a} ${mid-dy}L${b} ${mid+dy}`,'none',ink,2,.68);
  for(const [u,v] of [[a,mid-dy],[b,mid+dy]])path(`M${u} ${v-7}l7 7-7 7-7-7Z`,ink);
}

let y=top;
for(const [i,row] of tracks.entries()) {
  const [id,title,,color,h]=names[i];
  const mid=y+h/2;
  rect(42,mid-18,58,36,color,5,.15);
  text(71,mid+8,id,23,color,700,'middle');
  sans(118,mid+9,title,27,'#ece9ef');
  rect(left,y,span,h,'#24232f',6);
  for(let f=fps;f<frames;f+=fps)rect(pos(f)-1,y,2,h,'#393745');
  if(row[0].audio) audio(row,y,h,color);
  else for(const l of row) {
    const x=pos(l.at)+2,w=pos(l.at+l.frames)-x-3;
    if(l.src||l.video)film(l,x,y,w,h,!!l.src);
    else if(l.image)focus(l,x,y,w,h,color);
    else {
      rect(x,y,w,h,color,6);
      rect(x+6,y+7,3,h-14,ink,1,.4);
      text(x+20,y+h/2+8,l.text,id==='T1'?24:23,ink,id==='T1'?700:500,
        'start',id==='T1'?'Menlo':'Helvetica Neue');
    }
  }
  y+=h+gap;
}
const head=pos(cursor);
rect(head-4,top-10,8,bottom-top+24,bg,0,.55);
rect(head-2,top-12,4,bottom-top+26,'#ff633c');
path(`M${head-13} ${top-32}h26v15l-13 12-13-12Z`,'#ff633c');
run('rsvg-convert',['-o','docs/qut.png'],{input:svg+'</svg>'});
console.log(tracks.map((row,i)=>names[i][0]+' '+row.map(x=>x.id).join(' ')).join('\n'));
