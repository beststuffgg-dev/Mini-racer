# Draws the wordmark and the emblem that the icons are made from. Usage: python3 scripts/logo.py godot
# Needs fonttools (pip install fonttools), which reads the letters' outlines.
import sys
from math import atan2, cos, dist, pi, radians, sin
from pathlib import Path
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
OUT=sys.argv[1]
RUST,GOLD,CREAM,DARK='#b4501c','#f2a93b','#ffe9bd','#17120e'
FONT=TTFont(Path(__file__).parent/'fonts/Saira-BlackItalic.ttf')
CAP,SLANT=100,.21           # height of a capital, and how far it leans per unit of height
def word(text,x,y,colour):
    """Capitals standing on y from x on; gives the SVG and where they end."""
    glyphs,names=FONT.getGlyphSet(),FONT.getBestCmap()
    k=CAP/FONT['OS/2'].sCapHeight
    pen=SVGPathPen(glyphs,lambda v:f'{v:.1f}')
    for ch in text:
        glyph=glyphs[names[ord(ch)]]
        glyph.draw(TransformPen(pen,(k,0,0,-k,x,y))); x+=glyph.width*k
    return f'<path fill="{colour}" d="{pen.getCommands()}"/>',x
def wordmark():
    """ROADWAY over RACER, with a road of three stripes running into the second word."""
    first,right=word('ROADWAY',4,CAP+4,GOLD)
    low=2*CAP+24
    _,width=word('RACER',0,low,CREAM)
    start=right-width-SLANT*(CAP+20)
    second,_=word('RACER',start,low,CREAM)
    road=''
    for top,tall,colour in ((0,30,RUST),(40,24,GOLD),(74,26,CREAM)):
        a,b=low-CAP+top,low-CAP+top+tall
        lean=lambda y:SLANT*(low-y)
        left,end=-22,start-10
        road+=f'<path fill="{colour}" d="M{left+lean(a):.1f} {a}H{end+lean(a):.1f}L{end+lean(b):.1f} {b}H{left+lean(b):.1f}Z"/>'
    w,h=right+14,low+4
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0f}" height="{h}" viewBox="-24 0 {w+24:.0f} {h}">{first}{road}{second}</svg>\n'
Path(OUT,'logo.svg').write_text(wordmark())
# The emblem: a saloon flying at you over a jump, seen from below its front corner.
# One line starts just clear of the nose, runs all the way round, turns into the
# front bumper and goes on over the near front wheel. The car is line art
# before a yellow sky, or a silhouette as white as the line. It is a simple 3D
# shape, drawn far to near into a mask that says where the colour goes.
WHITE='#ffffff'
BLACK='#000000'
DUSK,GLOW,HILL='#5a3a12','#a8691a','#3a240e'   # the sky from the top down, and the hills
RING,LINE,THIN=5.2,3.4,2.2   # line widths: the ring with the bumper, the car, its details
SOLID_EDGE,GAP=2.4,1.5         # in the solid version: rounding, and the space round the wheels
YAW,PITCH,ROLL,BELOW,AWAY=52,5,-3,8,6.5   # how the car is held, and the camera
WIDE,BASE,NOSE,BELT,ROOF=.86,.27,.80,.96,1.58   # half width, then heights
FRONT,BACK=1.86,-2.18        # ends of the body; +z is ahead
AXLES,TYRE,HUB_Y=(-1.38,1.12),0.36,.17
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
        if not r or not closed and i in (0,len(points)-1): d.append('%.2f %.2f'%p); continue
        before,after=points[i-1],points[(i+1)%len(points)]
        a,b=(towards(p,q,min(r,dist(p,q)*.45)) for q in (before,after))
        d.append('%.1f %.1fQ%.1f %.1f %.1f %.1f'%(*a,*p,*b))
    return 'M'+'L'.join(d)+('Z' if closed else '')

def circle(x,y,z,r): return [(x,y+r*sin(k*pi/24),z+r*cos(k*pi/24)) for k in range(48)]
def arch(z):
    """The front to back edge of the body over a wheel."""
    return [(WIDE+.03,HUB_Y+.06+TYRE*sin(k*pi/14),z+TYRE*cos(k*pi/14)) for k in range(1,14)]

def car(place,solid):
    """The car for a mask, white where it shows: line art that hides what is
    behind it, or a solid shape with only the wheels set apart."""
    out=[]
    def draw(points,r,fill,stroke,width):
        out.append(f'<path d="{outline(points,True,r)}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"/>')
    def face(points,r=1.5):
        points=[place(p) for p in points]
        draw(points,r,WHITE,WHITE,SOLID_EDGE) if solid else draw(points,r,BLACK,WHITE,LINE)
    def detail(points,r=1,width=THIN):
        if not solid: draw([place(p) for p in points],r,'none',WHITE,width)
    def spot(points):
        points=[place(p) for p in points]
        if not solid: draw(points,0,WHITE,WHITE,.4)
    def wheel(x,z,tread):
        tyre=hull([place(p) for side in (x,x-tread) for p in circle(side,HUB_Y,z,TYRE)])
        if solid: draw(tyre,0,WHITE,BLACK,2*GAP); return
        draw(tyre,0,BLACK,WHITE,LINE)
        if tread: detail(circle(x,HUB_Y,z,TYRE),0)
        spot(circle(x,HUB_Y,z,TYRE*.42))
    W,top=WIDE,WIDE-.2
    # The cabin: windscreen, then the side with its two windows.
    face([(W-.04,BELT,.82),(top,ROOF,.1),(-top,ROOF,.1),(-W+.04,BELT,.82)])
    def side(y,z): return (W+(top-W)*(y-BELT)/(ROOF-BELT),y,z)
    face([side(BELT,.86),side(ROOF,.1),side(ROOF,-.72),side(BELT,-1.22)])
    detail([side(BELT,-.34),side(ROOF,-.34)],0)
    # Under tray and the far front wheel, whose top the nose hides.
    face([(W,BASE,FRONT),(-W,BASE,FRONT),(-W,BASE,BACK+.2),(W,BASE,BACK+.2)])
    wheel(-W+.12,AXLES[1],0)
    # Near wheels, and the side of the body cut out over them.
    for z in AXLES: wheel(W+.03,z,.28)
    rear,front=map(arch,AXLES)
    face([(W,BASE,FRONT),(W,NOSE,FRONT-.05),(W,BELT,.84),(W,BELT,-1.22),(W,BELT-.02,BACK),(W,.45,BACK+.04),(W,BASE,BACK+.2)]+rear[::-1]+front[::-1])
    for z in (.62,-.34): detail([(W,BELT,z),(W,BASE+.03,z)],0)
    # The nose with two pairs of round lamps.
    face([(W,BASE,FRONT),(W,NOSE,FRONT-.05),(-W,NOSE,FRONT-.05),(-W,BASE,FRONT)])
    for x in (.6,.27,-.27,-.6):
        spot([(x+a,(BASE+NOSE)/2+.02+b-HUB_Y,FRONT) for _,b,a in circle(0,HUB_Y,0,.14)])
    return ''.join(out)

def view(half,corner):
    """What shows inside the ring: a sky at dusk with a low sun, hills, and a road below."""
    edge=f'<clipPath id="ring"><rect x="{-half}" y="{-half}" width="{2*half}" height="{2*half}" rx="{corner}"/></clipPath>'
    bands=''.join(f'<rect x="-60" y="{y}" width="120" height="60" fill="{c}"/>' for y,c in ((-60,DUSK),(-24,'#7f5016'),(4,GLOW)))
    sun=f'<circle cx="-14" cy="27" r="13" fill="#d08a26"/>'
    hills=f'<path d="M-60 32L-40 24L-24 31L-6 26L14 33L34 25L60 33V60H-60Z" fill="{HILL}"/>'
    ground=f'<rect x="-60" y="35" width="120" height="30" fill="{DARK}"/>'
    dashes=''.join(f'<path d="M{x} 44H{x+15}L{x+12} 47.5H{x-3}Z" fill="#a8691a"/>' for x in (-42,-16,10,36))
    return f'{edge}<g clip-path="url(#ring)">{bands}{sun}{hills}{ground}{dashes}</g>'

def emblem(square=False,back='',scale=1.0,solid=False):
    half,corner=57,30
    gap,turn=9,8             # clear space over the nose; size of the bend into the bumper
    size,tilt,joins=(25.2,radians(-16),-8) if square else (24.8,radians(-13),-10)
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
    scene='' if solid else view(half,corner if square else half)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="432" height="432" viewBox="-64 -64 128 128">{back}<g transform="scale({scale})">'
        f'<mask id="lines" maskUnits="userSpaceOnUse" x="-64" y="-64" width="128" height="128"><g stroke-linejoin="round" stroke-linecap="round">{car(place,solid)}{ring}</g></mask>'
        f'{scene}<rect x="-64" y="-64" width="128" height="128" fill="{WHITE if solid else GOLD}" mask="url(#lines)"/></g></svg>\n')
SOLID=f'<rect x="-64" y="-64" width="128" height="128" fill="{DARK}"/>'
def save(name,svg): open(f'{OUT}/{name}.svg','w').write(svg)
save('emblem',emblem())
save('icon_circle',emblem(back=SOLID))
save('icon_square',emblem(True,SOLID))
# Android shows the middle two thirds of these, in a shape the phone chooses.
save('icon_foreground_circle',emblem(scale=0.68))
save('icon_foreground_square',emblem(True,scale=0.6))
save('silhouette',emblem(solid=True))
save('icon_background',f'<svg xmlns="http://www.w3.org/2000/svg" width="432" height="432" viewBox="-64 -64 128 128">{SOLID}</svg>\n')
