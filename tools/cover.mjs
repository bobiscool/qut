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
