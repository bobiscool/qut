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
