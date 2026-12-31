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
# It comes in colour before a sky, and as a white silhouette that one line runs
# round and into. The car is a simple 3D shape in flat colours, drawn far to near.
WHITE='#ffffff'
BLACK='#000000'
SHADE,GLASS,RUBBER,TRAY='#d5832a','#2c231d','#54463b','#3a2e26'   # the side, windows, tyres and belly
SHINE='#d8bd8a'             # the bumper's end
SKY,HILL,GROUND=('#16424a','#23636a','#4b8f8a','#f3d9a0'),'#7a3b1c','#2a1c14'   # from the top down
RING,SEAM=5.2,1.3            # line widths: the ring with the bumper, and the gaps between panels
SOLID_EDGE,GAP=2.4,1.5       # in the silhouette: rounding, and the space round the wheels
YAW,PITCH,ROLL,BELOW,AWAY=52,5,-3,8,6.5   # how the car is held, and the camera
WIDE,BASE,NOSE,BELT,ROOF=.86,.27,.80,.96,1.58   # half width, then heights
FRONT,BACK=1.86,-2.18        # ends of the body; +z is ahead
AXLES,TYRE,HUB_Y=(-1.38,1.12),0.36,.17
HALF,CORNER,MIDDLE=57,30,(1,-3)   # size of the picture, and where the car is in it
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

def car(place):
    """The car's panels; `place` takes points of the car to the page."""
    out=[]
    def face(points,fill,r=1.5,seam=SEAM):
        points=[place(p) for p in points]
        out.append(f'<path d="{outline(points,True,r)}" fill="{fill}" stroke="{DARK}" stroke-width="{seam}"/>')
    def disc(x,y,z,r,fill): face(circle(x,y,z,r),fill,0,0)
    def wheel(x,z,tread):
        rim=[place(p) for side in (x,x-tread) for p in circle(side,HUB_Y,z,TYRE)]
        out.append(f'<path d="{outline(hull(rim))}" fill="{TRAY if tread else RUBBER}" stroke="{DARK}" stroke-width="{2*SEAM}"/>')
        disc(x,HUB_Y,z,TYRE,RUBBER)
        disc(x,HUB_Y,z,TYRE*.56,WHITE)
        disc(x,HUB_Y,z,TYRE*.2,RUBBER)
    W,top=WIDE,WIDE-.2
    # The cabin: roof line, windscreen, then the side with its two windows.
    face([(W-.04,BELT,.82),(top,ROOF,.1),(-top,ROOF,.1),(-W+.04,BELT,.82)],GOLD)
    face([(W-.15,BELT+.04,.74),(top-.09,ROOF-.09,.17),(-top+.09,ROOF-.09,.17),(-W+.15,BELT+.04,.74)],GLASS,1,0)
    def side(y,z): return (W+(top-W)*(y-BELT)/(ROOF-BELT),y,z)
    face([side(BELT,.86),side(ROOF,.1),side(ROOF,-.72),side(BELT,-1.22)],SHADE)
    low,high=BELT+.05,ROOF-.1
    face([side(low,.62),side(high,.08),side(high,-.28),side(low,-.28)],GLASS,1,0)
    face([side(low,-.4),side(high,-.4),side(high,-.68),side(low,-1.0)],GLASS,1,0)
    # Under tray and the far front wheel, whose top the nose hides.
    face([(W,BASE,FRONT),(-W,BASE,FRONT),(-W,BASE,BACK+.2),(W,BASE,BACK+.2)],TRAY)
    wheel(-W+.12,AXLES[1],0)
    # Near wheels, and the side of the body cut out over them.
    for z in AXLES: wheel(W+.03,z,.28)
    face(flank(),SHADE)
    # Door gaps, handles, a chrome strip, and the lamps that wrap round the corners.
    for z in (.62,-.34,-1.0): face([(W,BELT,z),(W,BASE+.14,z)],DARK,0,.8)
    for z in (-.24,-.9): face([(W,BELT-.08,z),(W,BELT-.08,z+.17),(W,BELT-.12,z+.17),(W,BELT-.12,z)],CREAM,0,0)
    face([(W,.74,FRONT-.32),(W,.74,BACK+.3),(W,.69,BACK+.3),(W,.69,FRONT-.32)],CREAM,0,0)
    face([(W,NOSE-.04,FRONT-.06),(W,NOSE-.04,FRONT-.2),(W,.5,FRONT-.2),(W,.5,FRONT-.03)],CREAM,0,0)
    face([(W,BELT-.1,BACK),(W,BELT-.1,BACK+.22),(W,.62,BACK+.22),(W,.62,BACK+.03)],RUST,0,0)
    # The nose: a dark grille with two pairs of round lamps.
    face([(W,BASE,FRONT),(W,NOSE,FRONT-.05),(-W,NOSE,FRONT-.05),(-W,BASE,FRONT)],GOLD)
    face([(W-.08,BASE+.13,FRONT),(W-.08,NOSE-.08,FRONT),(-W+.08,NOSE-.08,FRONT),(-W+.08,BASE+.13,FRONT)],DARK,1,0)
    for x in (.62,.32,-.32,-.62):
        face([(x+a,(BASE+NOSE)/2+.02+b-HUB_Y,FRONT) for _,b,a in circle(0,HUB_Y,0,.135)],CREAM,0,0)
    # The bumper runs round the corner to the wheel.
    face([(W+.05,BASE+.13,FRONT+.05),(-W-.05,BASE+.13,FRONT+.05),(-W-.05,BASE-.03,FRONT+.05),(W+.05,BASE-.03,FRONT+.05)],CREAM,1)
    face([(W+.05,BASE+.13,FRONT+.05),(W+.05,BASE+.13,FRONT-.33),(W+.05,BASE-.03,FRONT-.33),(W+.05,BASE-.03,FRONT+.05)],SHINE,1)
    return ''.join(out)

def silhouette(place,line):
    """The car and the line for a mask: solid, with only the near wheels set apart."""
    out=[]
    def draw(points,r,stroke,width):
        out.append(f'<path d="{outline(points,True,r)}" fill="{WHITE}" stroke="{stroke}" stroke-width="{width}"/>')
    def face(points): draw([place(p) for p in points],1.5,WHITE,SOLID_EDGE)
    def wheel(x,z,tread): draw(hull([place(p) for side in (x,x-tread) for p in circle(side,HUB_Y,z,TYRE)]),0,BLACK,2*GAP)
    W,top=WIDE,WIDE-.2
    wheel(-W+.12,AXLES[1],0)
    face([(W-.04,BELT,.82),(top,ROOF,.1),(-top,ROOF,.1),(-W+.04,BELT,.82)])
    face([(W,BELT,.86),(top,ROOF,.1),(top,ROOF,-.72),(W,BELT,-1.22)])
    face([(W,BASE,FRONT),(-W,BASE,FRONT),(-W,BASE,BACK+.2),(W,BASE,BACK+.2)])
    face(flank())
    face([(W,BASE,FRONT),(W,NOSE,FRONT-.05),(-W,NOSE,FRONT-.05),(-W,BASE,FRONT)])
    out.append(line)
    for z in AXLES: wheel(W+.03,z,.28)
    return ''.join(out)

def flank():
    """The side of the body, cut out over the wheels."""
    rear,front=map(arch,AXLES)
    return [(WIDE,BASE,FRONT),(WIDE,NOSE,FRONT-.05),(WIDE,BELT,.84),(WIDE,BELT,-1.22),(WIDE,BELT-.02,BACK),(WIDE,.45,BACK+.04),(WIDE,BASE,BACK+.2)]+rear[::-1]+front[::-1]

def view(corner):
    """A picture of the sky, with hills and a road below. Endless if it has no corners."""
    edge=f'<clipPath id="edge"><rect x="{-HALF}" y="{-HALF}" width="{2*HALF}" height="{2*HALF}" rx="{corner}"/></clipPath>'
    bands=''.join(f'<rect x="-100" y="{y}" width="200" height="{h}" fill="{c}"/>' for y,h,c in zip((-100,-30,-8,10),(71,23,19,30),SKY))
    sun=f'<circle cx="26" cy="22" r="15" fill="{GOLD}"/>'
    hills=f'<path d="M-100 24L-80 30L-60 26L-42 20L-25 28L-6 22L14 31L32 22L56 29L78 21L100 28V60H-100Z" fill="{HILL}"/>'
    ground=f'<rect x="-100" y="33" width="200" height="67" fill="{GROUND}"/>'
    dashes=''.join(f'<path d="M{x} 43H{x+15}L{x+12} 46.5H{x-3}Z" fill="{CREAM}"/>' for x in range(-94,95,26))
    clip=' clip-path="url(#edge)"' if corner else ''
    return f'{edge if corner else ""}<g{clip}>{bands}{sun}{hills}{ground}{dashes}</g>'

def drawing(inside,back='',scale=1.0):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="432" height="432" viewBox="-64 -64 128 128">{back}'
        f'<g transform="scale({scale})" stroke-linejoin="round" stroke-linecap="round">{inside}</g></svg>\n')

def emblem(corner=HALF,back=''):
    """The car in colour, jumping before the view."""
    return drawing(view(corner)+jump(),back)

def jump():
    size,tilt=25.5,radians(-13)
    def place(p):
        x,y=look(p)
        return (x*cos(tilt)-y*sin(tilt))*size+MIDDLE[0],(x*sin(tilt)+y*cos(tilt))*size+MIDDLE[1]
    return car(place)

def line_emblem(scale=1.0):
    """The silhouette. One line starts just clear of the nose, runs all the way
    round, turns into the front bumper and goes on over the near front wheel."""
    gap,turn=9,8             # clear space over the nose; size of the bend into the bumper
    size,tilt,joins,h=24.8,radians(-13),-10,HALF
    def flat(p):
        x,y=look(p)
        return (x*cos(tilt)-y*sin(tilt))*size,(x*sin(tilt)+y*cos(tilt))*size
    # The far end of the bumper lies on the ring, a little above the middle.
    end=((h**2-joins**2)**.5,joins)
    x,y=flat((-WIDE-LIP,BASE,FRONT+.03))
    place=lambda p:(flat(p)[0]+end[0]-x,flat(p)[1]+end[1]-y)
    near,top=place((WIDE+.03,BASE,FRONT+.03)),place((-WIDE,NOSE,FRONT-.05))
    # Round from above the nose to just under the bumper ...
    a=atan2(top[1],top[0])-gap/h; b=atan2(joins,end[0])+turn/h
    ring=f'M{h*cos(a):.1f} {h*sin(a):.1f}A{h} {h} 0 1 0 {h*cos(b):.1f} {h*sin(b):.1f}'
    bend=(h*cos(b)+turn*.65*sin(b),h*sin(b)-turn*.65*cos(b))
    # ... then bend into it, along it, and over the near front wheel.
    over=[place(p) for p in arch(AXLES[1])]
    bumper=towards(end,near,turn)
    ring+='C%.1f %.1f %.1f %.1f %.1f %.1f'%(*bend,*towards(end,near,turn*.35),*bumper)
    ring+=outline([bumper,near,over[1]],False,3).replace('M','L',1)+''.join('L%.1f %.1f'%p for p in over[2:])
    ring=f'<path d="{ring}" fill="none" stroke="{WHITE}" stroke-width="{RING}"/>'
    whole='x="-64" y="-64" width="128" height="128"'
    return drawing(f'<mask id="shape" maskUnits="userSpaceOnUse" {whole}>{silhouette(place,ring)}</mask><rect {whole} fill="{WHITE}" mask="url(#shape)"/>',scale=scale)
SOLID=f'<rect x="-64" y="-64" width="128" height="128" fill="{DARK}"/>'
def save(name,svg): open(f'{OUT}/{name}.svg','w').write(svg)
save('emblem',emblem())
save('icon_circle',emblem(back=SOLID))
save('icon_square',emblem(CORNER,SOLID))
# Android shows the middle two thirds of these, in a shape the phone chooses.
save('icon_foreground',drawing(jump(),scale=0.62))
save('icon_background',drawing(view(None),scale=0.68))
save('silhouette',line_emblem())
