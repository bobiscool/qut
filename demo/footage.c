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
