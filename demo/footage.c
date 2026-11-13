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
