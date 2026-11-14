// Original procedural animation. Development fixture only, not part of Qut.
#include <cairo.h>
#include <math.h>
#include <stdio.h>
#define pi 3.14159265
#define C cairo_t
static C *c;
#define save() cairo_save(c)
#define restore() cairo_restore(c)
#define tr(x,y) cairo_translate(c,x,y)
#define rot(z) cairo_rotate(c,z)
#define m(x,y) cairo_move_to(c,x,y)
#define l(x,y) cairo_line_to(c,x,y)
#define b(x,y,x1,y1,x2,y2) cairo_curve_to(c,x,y,x1,y1,x2,y2)
void ink(int p){cairo_set_source_rgb(c,((p>>16)&255)/255.,((p>>8)&255)/255.,(p&255)/255.);}
void fill(int p){ink(p);cairo_fill(c);}
void edge(int p,double w){ink(p);cairo_set_line_width(c,w);cairo_stroke(c);}
void dot(int p,double x,double y,double w,double h){
 if(w<=0||h<=0)return;
 save();tr(x,y);cairo_scale(c,w,h);cairo_arc(c,0,0,1,0,2*pi);restore();fill(p);}
void boxc(int p,double x,double y,double w,double h){cairo_rectangle(c,x,y,w,h);fill(p);}
double clamp(double t){return fmax(0,fmin(1,t));}
double ease(double v,double a,double z){v=clamp((v-a)/(z-a));return v*v*(3-2*v);}
int night=0x1d2130,cat=0x222638,cream=0xffefd0,orange=0xff5436;
void plant(){
 for(int i=0;i<6;i++){
  save();tr(47,415);rot(-.94+.42*i);double y=-120-37*(i%3);
  m(0,0);l(0,y+13);edge(0x27594e,6);
  m(0,y+83);b(-67,y+44,-28,y-39,0,y-55);b(50,y+9,41,y+56,0,y+83);fill(i%2?0x23625a:0x308072);
  m(0,y+83);l(0,y-29);edge(0x8bb67f,3);restore();
 }
 boxc(0xc85940,-60,374,201,25);m(-60,399);l(127,399);l(112,473);l(-59,473);fill(0xb64631);
}
void city(double t){
 boxc(0xffbc8c,0,0,1280,720);
 dot(0xffe6a0,958,157,106,106);
 dot(0xffedbb,960,154,99,99);
 for(int i=0;i<5;i++){
  int x=(i*367+13)%1400-80+t*5,y=47+43*(i%4);
  dot(0xffd69c,x,y,108,5);dot(0xffd69c,x-30,y-6,33,7);
 }
 for(int j=0;j<2;j++){
  int col=j?0xb77875:0xe89676;
  for(int i=0;i<23;i++){
   int x=i*70-15-j*42,y=225+(i*117)%99+j*75;
   boxc(col,x,y,78,270);
   boxc(col,x+23,y-16,34,22);boxc(col,x+42,y-33,4,22);
   for(int a=0;a<3;a++)for(int o=0;o<5;o++)if((a*i+j+o)%4)boxc((i+a+o)%4?0xffb578:0x895568,x+11+18*a,y+15+o*27,10,13);
  }
 }
 boxc(0x864c54,1110,153,12,350);boxc(0x864c54,1070,174,94,8);
 for(int i=0;i<3;i++){
  m(-50,9+i*23);b(460,310+28*i,770,234+i*20,1115,147+i*22);l(1290,109+21*i);edge(0x864c54,3);
 }
 for(int i=0;i<4;i++){int x=1090+19*i;boxc(0x864c54,x,159,6,18);}
 for(int i=0;i<3;i++){
  save();tr(698+i*72-t*12,129+i%2*23);rot(-.25);double y=sin(t*7+i)*9;
  m(-14,y-5);b(-7,y-7,-4,-4,0,1);b(2,-4,7,y-8,14,y-5);edge(0x994855,3);restore();
 }
 for(int i=0;i<3;i++){
  int x=i==0?108:i==1?724:1213;
  boxc(0x59414b,x,0,32,535);boxc(0x81504e,x+21,0,9,530);boxc(0xffda8b,x+30,0,5,520);
 }
 boxc(0x744052,0,443,1280,34);boxc(0xe48967,0,443,1280,5);
 boxc(0x653340,0,477,1280,243);
 boxc(0x965248,0,492,1280,7);
 boxc(0x8d4747,0,639,1280,80);
 boxc(0xffbe79,0,457,1010,99);boxc(0xc06146,0,556,1010,35);
 boxc(0xff9862,0,553,1010,8);boxc(0x562e3c,0,591,934,175);boxc(0x813e40,0,591,909,133);
 for(int i=0;i<3;i++)boxc(0xdf7951,0,605+i*52,910,3);
 m(0,459);l(649,459);l(441,556);l(0,556);fill(0xeb9160);
 m(896,457);l(942,457);l(752,556);l(669,556);fill(0xf39b5e);
 plant();
}
void cup(double t,double dx){
 double f=fmax(0,t-2.38),u=clamp(f/.67);
 if(u>=1)return;
 dot(0x994344,881+dx,515,118*(1-u*4),13);
 save();tr(909+dx+332*f,447+1200*f*f-14*sin(u*pi));rot(f*3.7);
 m(48,-47);b(151,-68,135,33,58,36);edge(0xa72a29,25);
 m(48,-53);b(147,-75,130,29,58,32);edge(0xfa442e,19);
 m(-69,-77);l(-60,43);b(-59,79,57,80,61,43);l(69,-77);fill(0xb82a2c);
 m(-28,-77);l(-21,47);b(-20,71,57,73,61,43);l(69,-77);fill(orange);
 dot(0xff9161,0,-75,70,16);dot(0x75323a,0,-75,62,10);
 m(49,-46);l(45,21);edge(0xffaa75,8);
 m(1,31);b(-61,-11,-15,-42,1,-16);b(22,-44,58,-7,1,31);fill(cream);
 restore();
 for(int i=0;i<2&&f<.05;i++){
  double x=897+35*i+dx,y=349;
  for(int j=0;j<5;j++){
   double a=sin(t*4+i+j*.92)*9;
   if(j==0){m(x+a,y);}else{l(x+a,y-j*18);}
  }edge(0xffe2b1,5);
 }
}
void kitty(double t){
 double reach=ease(t,1.22,2.03),dx=113*ease(t,2.03,2.38),back=ease(t,2.55,2.94),sleep=ease(t,4.21,4.48);
 double look=ease(t,.5,.6)-ease(t,1.12,1.22)+ease(t,2.93,3.01);
 double pop=sin(clamp((t-2.93)/.29)*pi),breath=sin(t*3.7)*3;
 double px=622+187*reach+dx-333*back, py=477-32*sin(reach*pi)-42*reach+46*back;
 double x=477+46*reach-36*back,y=304+breath+sleep*(51+breath)-15*pop;
 dot(0x9c493d,461,507,294,27);
 m(428,442);b(127,562,132,263,211+22*sin(3*t),274+25*cos(3*t));edge(night,60);
 dot(night,440,423,221,80);
 dot(night,382,484,78,34);
 for(int i=0;i<2;i++){m(377+i*24,515);l(379+i*24,503);edge(0x595068,4);}
 m(534,437);b(611,456,px-63,py,px,py);edge(night,76);dot(cat,px,py,44,40);
 for(int i=0;i<2;i++){m(px+17,py+i*15);l(px+39,py-3+i*15);edge(0x696478,4);}
 save();tr(x,y);rot(.058*(reach-back)+sleep*.095);
 for(int i=-1;i<=1;i+=2){
  save();cairo_scale(c,i,1);rot(-.035*sin(t*4+i)+pop*.09);
  m(43,-118);b(112,-175,170,-236,183,-202);l(194,-6);fill(cat);
  m(106,-124);l(165,-182);l(168,-79);fill(0xe27171);restore();
 }
 dot(cat,0,0,207,157);
 m(-29,-158);l(-39,-181);l(-6,-160);l(12,-182);l(18,-147);fill(cat);
 for(int side=-1;side<=1;side+=2){
  save();tr(88*side,3);
  double blink=clamp(1-sin(pi*clamp((t-.94)/.145))-sleep);
  if(blink>.05){
   dot(0xffdb81,0,0,61+pop*5,68*blink);
   double eye=25*(1-look),ey=13*(1-look)+12*ease(t,2.27,2.72)*(1-look);
   dot(0x111721,eye,ey*blink,29+look*9,(45+look*3)*blink);
   dot(0xfff6df,eye-9,(ey-23)*blink,8,9*blink);
  }else{m(-42,0);b(-28,15,22,18,42,0);edge(0xe8c29f,6);}
  restore();
  for(int i=0;i<3;i++){m(151*side,62+i*14);l((234+i*7)*side,44+i*30);edge(0xffdaac,3);}
 }
 m(-14,51);l(14,51);l(0,65);fill(0xff9281);
 m(-25,72);b(-15,83,-6,80,0,66);b(8,79,17,81,26,71);edge(cream,3.6);
 if(sleep>.98){
  for(int i=0;i<3;i++){
   double a=clamp((t-4.48-.28*i)*1.7);if(a<.05)continue;
   save();tr(217+i*57,-45-i*54-14*sin(3*t+i));rot(.15*sin(t*4+i));cairo_scale(c,a,a);
   m(-16,-18);l(16,-18);l(-16,19);l(16,19);edge(cream,8);restore();
  }
 }
 restore();cup(t,dx);
}
int main(){cairo_surface_t *s=cairo_image_surface_create(CAIRO_FORMAT_RGB24,1280,720);
 c=cairo_create(s);cairo_set_line_cap(c,CAIRO_LINE_CAP_ROUND);cairo_set_line_join(c,CAIRO_LINE_JOIN_ROUND);
 for(int i=0;i<210;i++){double t=i/30.;city(t);kitty(t);cairo_surface_flush(s);fwrite(cairo_image_surface_get_data(s),4,1280*720,stdout);}
 cairo_destroy(c);cairo_surface_destroy(s);return 0;}
