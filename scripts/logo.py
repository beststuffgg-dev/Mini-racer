# Draws the wordmark and the emblem that the icons are made from. Usage: python3 scripts/logo.py godot
import sys
from math import atan2, cos, pi, radians, sin
OUT=sys.argv[1]
RUST,GOLD,CREAM,DARK='#b4501c','#f2a93b','#ffe9bd','#17120e'
# Letters on a 100 high grid, stroke centre lines; (path, width).
H=100
R="M0 100V0H34A26 26 0 0 1 34 52H0M30 52L60 100"
L={
'M':("M0 100V0L38 52L76 0V100",76),
'I':("M0 0V100",0),
'N':("M0 100V0L60 100V0",60),
'R':(R,60),
'A':("M0 100V30A30 30 0 0 1 60 30V100M0 62H60",60),
'C':("M62 0H32A32 32 0 0 0 0 32V68A32 32 0 0 0 32 100H62",62),
'E':("M58 0H0V100H58M0 50H50",58),
}
def stripes(d,scale=1.0):
    # wide to narrow: rust, gap, gold, gap, cream
    w=[(30,RUST),(23,DARK),(18,GOLD),(9.5,DARK),(5,CREAM)]
    return ''.join(f'<path d="{d}" stroke="{c}" stroke-width="{x*scale}"/>' for x,c in w)
def word(text,x0=0):
    x=x0; parts=[]
    for ch in text:
        if ch==' ': x+=52; continue
        d,w=L[ch]
        parts.append((d,x)); x+=w+46
    return parts,x-46
parts,w=word("MINI RACER")
pad=26
body=''.join(f'<g transform="translate({x+pad} {pad})">{stripes(d)}</g>' for d,x in parts)
W=w+2*pad; HH=H+2*pad
open(OUT+'/logo.svg','w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{HH}" viewBox="0 0 {W} {HH}"><g fill="none" stroke-linejoin="round" stroke-linecap="butt">{body}</g></svg>\n')
# The emblem: a rally car flying at you, seen from below its front corner. One
# line starts just clear of the nose, runs all the way round and becomes the
# front bumper; the back of the car hangs free inside it. The car is a simple 3D
# shape, drawn far to near, each face filled so that it hides what is behind.
WHITE='#ffffff'
YAW,PITCH,AWAY=-40,17,5.6
WIDE,TRAY=.9,.3
def look(p):
    """Where a point of the car lands on the page. x is left, y up, z ahead."""
    x,y,z=p; y-=.6
    a=radians(PITCH); y,z=y*cos(a)+z*sin(a),z*cos(a)-y*sin(a)
    a=radians(YAW); x,z=x*cos(a)+z*sin(a),z*cos(a)-x*sin(a)
    f=AWAY/(AWAY-z)
    return -x*f,-y*f
def hull(points):
    points=sorted(set(points))
    def half(ps):
        h=[]
        for p in ps:
            while len(h)>1 and (h[-1][0]-h[-2][0])*(p[1]-h[-2][1])<=(h[-1][1]-h[-2][1])*(p[0]-h[-2][0]): h.pop()
            h.append(p)
        return h[:-1]
    return half(points)+half(points[::-1])
def car(place):
    """The car's lines; `place` takes page points to where they belong."""
    out=[]
    def draw(points,width,colour,fill,closed):
        d='M'+'L'.join('%.1f %.1f'%place(p) for p in points)+('Z' if closed else '')
        out.append(f'<path d="{d}" stroke="{colour}" fill="{fill}" stroke-width="{width}"/>')
    def face(points,width=2.9,colour=WHITE,fill=DARK): draw([look(p) for p in points],width,colour,fill,True)
    def line(points,width=2,colour=WHITE): draw([look(p) for p in points],width,colour,'none',False)
    turn=lambda n:[2*pi*k/n for k in range(n)]
    def tyre(x0,x1,z,below):
        ring=[(x,.26+.36*sin(a),z+.36*cos(a)) for a in turn(48) for x in (x0,x1)]
        draw(hull([look(p) for p in ring if not below or p[1]<TRAY]),2.9,WHITE,DARK,True)
    def disc(r,z,width): face([(WIDE+.02,.26+r*sin(a),z+r*cos(a)) for a in turn(40)],width)
    W=WIDE; REAR,FRONT=-1.2,1.2
    # Cabin and wing.
    face([(W-.06,.92,.95),(.66,1.56,.12),(-.66,1.56,.12),(-W+.06,.92,.95)])
    face([(W-.04,.9,.95),(.66,1.56,.12),(.66,1.56,-1.15),(W-.04,.95,-1.75)])
    face([(W-.08,1.0,.62),(.7,1.44,.06),(.7,1.44,-1.05),(W-.08,1.0,-1.35)],2)
    line([(W-.08,1.0,-.45),(.7,1.44,-.45)])
    line([(W-.12,1.5,-1.95),(W-.12,.96,-1.85)],2.9)
    face([(W-.05,1.5,-1.7),(W-.05,1.5,-2.15),(-W+.05,1.5,-2.15),(-W+.05,1.5,-1.7)],2.9,GOLD)
    # Under tray, with its guard and the exhaust.
    face([(W,TRAY,1.95),(-W,TRAY,1.95),(-W,TRAY,-1.9),(W,TRAY,-1.9)])
    line([(.45,TRAY,1.9),(.45,TRAY,.6),(-.45,TRAY,.6),(-.45,TRAY,1.9)])
    line([(0,TRAY,.6),(0,TRAY,-1.9)])
    for z in (REAR,FRONT): tyre(-W+.06,-W+.36,z,True)
    for z in (REAR,FRONT): tyre(W+.02,W-.28,z,False)
    # The side, open over the wheels, with a stripe.
    def arch(z): return [(z+.43*cos(a),.33+.43*sin(a)) for a in [pi*k/12 for k in range(13)] if .33+.43*sin(a)>=TRAY]
    edge=[(1.98,.33),(2.0,.62),(1.88,.86),(.95,.95),(-1.75,.98),(-1.98,.88),(-1.95,.36),(-1.9,TRAY)]
    face([(W,y,z) for z,y in edge+arch(REAR)[::-1]+arch(FRONT)[::-1]+[(1.95,TRAY)]])
    for z in (REAR,FRONT): disc(.36,z,2.9); disc(.17,z,2)
    line([(W,.6,.68),(W,.62,-.68)],2.6,GOLD)
    # The nose, with two lamps and an intake.
    face([(W,TRAY,1.95),(W,.62,2.0),(W,.86,1.88),(-W,.86,1.88),(-W,.62,2.0),(-W,TRAY,1.95)])
    for x in (.6,-.6): face([(x+.18,.76,1.94),(x-.18,.76,1.94),(x-.18,.63,2.0),(x+.18,.63,2.0)],1.6,GOLD,GOLD)
    line([(.62,.46,1.99),(-.62,.46,1.99)],2.4)
    return ''.join(out)
def emblem(square=False,back='',scale=1.0):
    half,corner,width,gap=57,30,6,12
    if not square: corner=half
    size,turned=24.4,radians(7)
    def flat(p): return ((p[0]*cos(turned)-p[1]*sin(turned))*size,(p[0]*sin(turned)+p[1]*cos(turned))*size)
    # The low outer corner of the bumper lies on the line, a little above the middle.
    x,y=flat(look((-WIDE,TRAY,1.95))); joins=2.0
    reach=half if square else (half**2-joins**2)**.5
    place=lambda p:(flat(p)[0]+reach-x,flat(p)[1]+joins-y)
    top=place(look((-WIDE,.86,1.88)))
    straight=half-corner
    if square: start=(half,top[1]-gap)
    else: a=atan2(top[1],top[0])-gap/half; start=(half*cos(a),half*sin(a))
    if square and start[1]<-straight: a=atan2(start[1]+straight,corner); start=(straight+corner*cos(a),-straight+corner*sin(a))
    c,h,r=straight,half,corner
    path=(f'M{start[0]:.1f} {start[1]:.1f}A{r} {r} 0 0 0 {c} {-h}H{-c}A{r} {r} 0 0 0 {-h} {-c}V{c}'
        f'A{r} {r} 0 0 0 {-c} {h}H{c}A{r} {r} 0 0 0 '+(f'{h} {c}V{joins}' if square else f'{reach:.1f} {joins}'))
    ring=f'<path d="{path}" fill="none" stroke="{WHITE}" stroke-width="{width}"/>'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="432" height="432" viewBox="-64 -64 128 128">{back}'
        f'<g transform="scale({scale})" stroke-linejoin="round" stroke-linecap="round">{ring}{car(place)}</g></svg>\n')
SOLID=f'<rect x="-64" y="-64" width="128" height="128" fill="{DARK}"/>'
def save(name,svg): open(f'{OUT}/{name}.svg','w').write(svg)
save('emblem',emblem())
save('icon_circle',emblem(back=SOLID))
save('icon_square',emblem(True,SOLID))
# Android shows the middle two thirds of these, in a shape the phone chooses.
save('icon_foreground_circle',emblem(scale=0.68))
save('icon_foreground_square',emblem(True,scale=0.6))
save('icon_background',f'<svg xmlns="http://www.w3.org/2000/svg" width="432" height="432" viewBox="-64 -64 128 128">{SOLID}</svg>\n')
