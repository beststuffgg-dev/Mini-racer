# Draws the wordmark and the emblem that the icons are made from. Usage: python3 scripts/logo.py godot
import sys
from math import atan2, cos, dist, pi, radians, sin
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
# The emblem: an 80s rally hatchback flying at you over a jump, seen from below its
# front corner. One line starts just clear of the nose, runs all the way round,
# turns into the front bumper and goes on over the near front wheel. The back of
# the car hangs free inside it. The car is a simple 3D shape, drawn far to near;
# every face is filled so that it hides what is behind it.
WHITE='#ffffff'
RING,LINE=5.2,4.1            # line widths: the ring with the bumper, and the rest
YAW,PITCH,ROLL,BELOW,AWAY=41,6,-4,13,5   # how the car is held, and the camera
WIDE,BASE,NOSE,BELT,ROOF=.86,.27,0.8,0.92,1.95   # half width, then heights
FRONT,BACK=1.7,-1.54        # ends of the body; +z is ahead
AXLES,TYRE,HUB_Y=(-1.02,.98),0.36,.17
LIP=.16                      # how far the bumper sticks out beyond the far side

def axes():
    """Page directions (right, up, towards you) of the car's side, up and ahead."""
    yaw,pitch,roll,below=map(radians,(YAW,PITCH,ROLL,BELOW))
    side=(-cos(yaw),0,sin(yaw))
    up=(-sin(yaw)*sin(pitch),cos(pitch),-cos(yaw)*sin(pitch))
    ahead=(sin(yaw)*cos(pitch),sin(pitch),cos(yaw)*cos(pitch))
    side,up=[a*cos(roll)+b*sin(roll) for a,b in zip(side,up)],[b*cos(roll)-a*sin(roll) for a,b in zip(side,up)]
    return [(x,y*cos(below)+z*sin(below),z*cos(below)-y*sin(below)) for x,y,z in (side,up,ahead)]
AXES=axes()

def look(p):
    """Where a point of the car (side, up, ahead) lands on the page."""
    x,y,z=(sum(k*a[i] for k,a in zip((p[0],p[1]-.7,p[2]),AXES)) for i in range(3))
    return x*AWAY/(AWAY-z),-y*AWAY/(AWAY-z)

def hull(points):
    points=sorted(set(points))
    def half(ps):
        h=[]
        for p in ps:
            while len(h)>1 and (h[-1][0]-h[-2][0])*(p[1]-h[-2][1])<=(h[-1][1]-h[-2][1])*(p[0]-h[-2][0]): h.pop()
            h.append(p)
        return h[:-1]
    return half(points)+half(points[::-1])

def towards(a,b,length):
    k=length/dist(a,b)
    return a[0]+(b[0]-a[0])*k,a[1]+(b[1]-a[1])*k

def outline(points,closed=True,r=0):
    """An SVG path through page points, its corners rounded by about r."""
    d=[]
    for i,p in enumerate(points):
        if not r or not closed and i in (0,len(points)-1): d.append('%.1f %.1f'%p); continue
        before,after=points[i-1],points[(i+1)%len(points)]
        a,b=(towards(p,q,min(r,dist(p,q)*.45)) for q in (before,after))
        d.append('%.1f %.1fQ%.1f %.1f %.1f %.1f'%(*a,*p,*b))
    return 'M'+'L'.join(d)+('Z' if closed else '')

def circle(x,y,z,r): return [(x,y+r*sin(k*pi/24),z+r*cos(k*pi/24)) for k in range(48)]
def arch(z):
    """The front to back edge of the body over a wheel."""
    return [(WIDE+.03,HUB_Y+.06+TYRE*sin(k*pi/14),z+TYRE*cos(k*pi/14)) for k in range(1,14)]

def car(place):
    """The car's lines; `place` takes points of the car to the page."""
    out=[]
    def draw(points,r,colour,fill,width,closed=True):
        out.append(f'<path d="{outline(points,closed,r)}" stroke="{colour}" fill="{fill}" stroke-width="{width}"/>')
    def face(points,r=2,colour=WHITE,fill=DARK,width=LINE): draw([place(p) for p in points],r,colour,fill,width)
    def line(points): draw([place(p) for p in points],2,WHITE,'none',LINE,False)
    def spot(points,colour): face(points,0,colour,colour,.5)
    def wheel(x,z,tread):
        draw(hull([place(p) for side in (x,x-tread) for p in circle(side,HUB_Y,z,TYRE)]),0,WHITE,DARK,LINE)
        if tread: face(circle(x,HUB_Y,z,TYRE),0)
    def hub(x,z): spot(circle(x,HUB_Y,z,TYRE*.38),WHITE)
    W,pillar=WIDE,WIDE-.14
    # Roof wing, then the cabin: windscreen, side glass and door pillar.
    face([(W+.06,2.00,-1.3),(W+.06,2.07,-2.0),(-W,2.07,-2.0),(-W,2.00,-1.3)],1,GOLD,GOLD,2.4)
    face([(W-.05,BELT,.8),(pillar,ROOF,0.3),(-pillar,ROOF,0.3),(-W+.05,BELT,.8)])
    face([(W,BELT,.86),(pillar,ROOF,0.3),(pillar,ROOF,-1.4),(W,BELT,BACK)])
    line([(W,BELT,-.42),(pillar,ROOF,-.42)])
    # Under tray and the far front wheel, whose top the nose hides.
    face([(W,BASE,FRONT),(-W,BASE,FRONT),(-W,BASE,-1.5),(W,BASE,-1.5)],width=0)
    line([(-W,BASE,FRONT),(-W,BASE,-1.5),(W-.25,BASE,-1.5)])
    wheel(-W+.12,AXLES[1],0); hub(-W+.12,AXLES[1])
    # Near wheels, and the side of the body cut out over them.
    for z,tread in zip(AXLES,(.3,.26)): wheel(W+.03,z,tread)
    rear,front=map(arch,AXLES)
    face([(W,BASE,FRONT),(W,NOSE,FRONT-.05),(W,BELT,.8),(W,BELT,BACK),(W,.45,BACK+.06)]+rear[-3::-1]+front[::-1],1.6)
    for z in AXLES: hub(W+.03,z)
    # The nose with two pairs of lamps.
    face([(W,BASE,FRONT),(W,NOSE,FRONT-.05),(-W,NOSE,FRONT-.05),(-W,BASE,FRONT)])
    for x in (.58,.24,-.17,-.5): spot([(x+a,(BASE+NOSE)/2+.02+b-HUB_Y,FRONT) for _,b,a in circle(0,HUB_Y,0,.135)],GOLD)
    return ''.join(out)

def emblem(square=False,back='',scale=1.0):
    half,corner=57,30
    gap,turn=9,8             # clear space over the nose; size of the bend into the bumper
    size,tilt,joins=(26.2,radians(-16),-8) if square else (25.4,radians(-12),-10)
    def flat(p):
        x,y=look(p)
        return (x*cos(tilt)-y*sin(tilt))*size,(x*sin(tilt)+y*cos(tilt))*size
    # The far end of the bumper lies on the ring, a little above the middle.
    end=(half if square else (half**2-joins**2)**.5,joins)
    x,y=flat((-WIDE-LIP,BASE,FRONT+.03))
    place=lambda p:(flat(p)[0]+end[0]-x,flat(p)[1]+end[1]-y)
    near=place((WIDE+.03,BASE,FRONT+.03))
    top=place((-WIDE,NOSE,FRONT-.05))
    # Round from above the nose to just under the bumper ...
    s,h,r=half-corner,half,corner
    if square:
        a=atan2(min(top[1]-gap+s,0),corner)
        ring=(f'M{s+r*cos(a):.1f} {-s+r*sin(a):.1f}A{r} {r} 0 0 0 {s} {-h}H{-s}A{r} {r} 0 0 0 {-h} {-s}V{s}'
            f'A{r} {r} 0 0 0 {-s} {h}H{s}A{r} {r} 0 0 0 {h} {s}V{joins+turn}')
        bend=(h,joins+turn*.35)
    else:
        a=atan2(top[1],top[0])-gap/h; b=atan2(joins,end[0])+turn/h
        ring=f'M{h*cos(a):.1f} {h*sin(a):.1f}A{h} {h} 0 1 0 {h*cos(b):.1f} {h*sin(b):.1f}'
        bend=(h*cos(b)+turn*.65*sin(b),h*sin(b)-turn*.65*cos(b))
    # ... then bend into it, along it, and over the near front wheel.
    over=[place(p) for p in arch(AXLES[1])]
    bumper=towards(end,near,turn)
    ring+='C%.1f %.1f %.1f %.1f %.1f %.1f'%(*bend,*towards(end,near,turn*.35),*bumper)
    ring+=outline([bumper,near,over[1]],False,3).replace('M','L',1)+''.join('L%.1f %.1f'%p for p in over[2:])
    ring=f'<path d="{ring}" fill="none" stroke="{WHITE}" stroke-width="{RING}"/>'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="432" height="432" viewBox="-64 -64 128 128">{back}'
        f'<g transform="scale({scale})" stroke-linejoin="round" stroke-linecap="round">{car(place)}{ring}</g></svg>\n')
SOLID=f'<rect x="-64" y="-64" width="128" height="128" fill="{DARK}"/>'
def save(name,svg): open(f'{OUT}/{name}.svg','w').write(svg)
save('emblem',emblem())
save('icon_circle',emblem(back=SOLID))
save('icon_square',emblem(True,SOLID))
# Android shows the middle two thirds of these, in a shape the phone chooses.
save('icon_foreground_circle',emblem(scale=0.68))
save('icon_foreground_square',emblem(True,scale=0.6))
save('icon_background',f'<svg xmlns="http://www.w3.org/2000/svg" width="432" height="432" viewBox="-64 -64 128 128">{SOLID}</svg>\n')
