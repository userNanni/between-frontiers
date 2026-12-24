"""The landmarks a country may build in the game (`docs/monuments.pt-BR.md`), all drawn by hand here:
no model of others. Writes `assets/map/models/<key>.mesh`; the tools are those of `landmarks.py`."""
import math as m
import numpy as np
from landmarks import *

ROCK, ROCK_L, ROCK_D = '9a8a76', 'b5a48c', '75685a'
LEAF, LEAF_D = '6f8a4c', '55703c'
WHITE, PALE, GREY, DARK = 'fbf7ee', 'e6dfd0', 'b9b4a8', '5b5a57'


def loft(M, x, y, sections, colour, ch=.3, cap=None):
    """Chamfered blocks one on another: each section is height, width, depth, shift in x and y."""
    before = None
    for z, w, d, *shift in sections:
        i, j = (*shift, 0, 0)[:2]
        now = rect(x+i, y+j, z, w, d, min(w, d)*ch)
        if before:
            M.join(colour, before, now)
        before = now
    M.face(cap or colour, *before)


def strips(M, x, y, z, t, w, d, n, colour, part=.5, k=None):
    """Upright windows over the four sides of a block."""
    for l in range(4):
        F = facade(x, y, l*m.pi/2)
        a, b = (w, d) if l % 2 == 0 else (d, w)
        c = n if l % 2 == 0 else k or n
        for i in range(c):
            u = (i+.5)/c*a-a/2
            h = a/c*part/2
            M.face(colour, F(u-h, b/2+.0015, z), F(u+h, b/2+.0015, z), F(u+h, b/2+.0015, t), F(u-h, b/2+.0015, t))


def ball(M, x, y, z, r, n, colour, light=None, sy=1., sz=1.):
    rows = 6
    ring = lambda i: [(x+r*m.sin(i*m.pi/rows)*m.cos((k+.5)*m.tau/n), y+sy*r*m.sin(i*m.pi/rows)*m.sin((k+.5)*m.tau/n),
                       z-sz*r*m.cos(i*m.pi/rows)) for k in range(n)]
    for i in range(rows):
        M.join(light if light and i >= rows-2 else colour, ring(i), ring(i+1))


def crag(M, w, d, h, top, n, colour, seed, light=None, y=0.):
    """A rough hill: rings that shrink and wander."""
    rnd = np.random.default_rng(seed)
    rings = []
    steps = 5
    for i in range(steps+1):
        t = i/steps
        k = 1-(1-top)*t**.8
        rings.append([(w/2*k*m.cos(a)*(1+q), y+d/2*k*m.sin(a)*(1+s), h*t) for a, q, s in
                      zip([j*m.tau/n for j in range(n)], rnd.uniform(-.08, .08, n), rnd.uniform(-.08, .08, n))])
    for a, b in zip(rings, rings[1:]):
        for i in range(n):
            c = [colour, light or colour][int(rnd.integers(2))]
            M.face(c, a[i-1], a[i], b[i], b[i-1])
    M.face(light or colour, *rings[-1])


def person(M, x, y, z, s, colour, shade, arms):
    """A robed figure `s` tall, facing south; `arms` are pairs of points from the shoulders."""
    q = lambda v: s*v
    loft(M, x, y, [(z, q(.23), q(.19)), (z+q(.30), q(.20), q(.17)), (z+q(.62), q(.21), q(.15)),
                   (z+q(.80), q(.25), q(.13)), (z+q(.845), q(.10), q(.09))], colour)
    for u in (-.06, 0, .06):
        M.beam((x+q(u), y+q(.093), z), (x+q(u*.8), y+q(.079), z+q(.60)), q(.014), shade)
    ball(M, x, y, z+q(.925), q(.062), 8, colour, sz=1.25)
    for a, b, w, v in arms:
        M.beam((x+q(a[0]), y+q(a[1]), z+q(a[2])), (x+q(b[0]), y+q(b[1]), z+q(b[2])), q(w), colour, q(v), True)


OPEN = [((e*.06, 0, .775), (e*.47, 0, .775), .105, .075) for e in S]


def cristo_redentor():
    M = Mesh()
    crag(M, 1.0, .62, .34, .24, 14, LEAF_D, 3, LEAF)
    loft(M, 0, 0, [(.30, .30, .26), (.352, .25, .21)], ROCK, .25, PALE)
    M.box(0, 0, .35, .42, .12, .11, GREY, .02, PALE)
    person(M, 0, 0, .42, .58, WHITE, 'd3cbb9', OPEN)
    for e in S:  # The sleeves hang.
        a = [(e*.05, 0, .84), (e*.25, 0, .84), (e*.21, 0, .775), (e*.055, 0, .72)]
        M.join(WHITE, [(x, y-.03, z) for x, y, z in a], [(x, y+.03, z) for x, y, z in a])
        M.face(PALE, *[(x, y+.031, z) for x, y, z in a])
    return M


def cristo_rei():
    M = Mesh()
    crag(M, .62, .5, .07, .8, 12, LEAF_D, 5, LEAF)
    M.box(0, 0, .06, .10, .33, .29, STONE, .03, CREAM)
    for i, j in CORNERS:
        M.join(PALE, rect(i*.095, j*.075, .10, .062, .062), rect(i*.075, j*.058, .70, .050, .050))
        M.face('cfc4ae', *[(i*.095-.012, j*.075+.0315, .10), (i*.095+.012, j*.075+.0315, .10),
                           (i*.075+.010, j*.058+.0255, .70), (i*.075-.010, j*.058+.0255, .70)])
    M.box(0, 0, .695, .735, .235, .195, CREAM, .01, WHITE)
    M.box(0, 0, .735, .755, .14, .12, STONE, .02, CREAM)
    person(M, 0, 0, .755, .245, WHITE, 'd3cbb9', OPEN)
    return M


def empire_state():
    M = Mesh()
    M.depth = .8
    lime, light, pane = 'cdbfa6', 'e4d8c1', '6d7680'
    for z, t, w, d, n in [(0, .075, .40, .30, 13), (.075, .18, .335, .245, 11), (.18, .26, .29, .215, 10),
                          (.26, .665, .235, .175, 9), (.665, .725, .20, .15, 7), (.725, .765, .165, .125, 5)]:
        M.box(0, 0, z, t, w, d, lime, .012, light, False)
        strips(M, 0, 0, z+.006, t-.008, w-.03, d, n, pane, .42, n-3)
    for l in range(4):  # The middle bay stands out.
        F = facade(0, 0, l*m.pi/2)
        a = (.0875, .1175)[l % 2]
        for u in (-.036, .036):
            M.beam(F(u, a, .27), F(u, a, .70), .012, light)
    M.turned(0, 0, 8, [(.765, .06, light), (.785, .055, lime), (.80, .040, pane), (.848, .036, light), (.858, .040, 'aeb6bb'),
                       (.878, .022, 'aeb6bb'), (.888, .011, DARK), (.95, .007, DARK), (1, 0)])
    return M


def hoover_dam():
    M = Mesh()
    M.depth = 0.85
    wall, light, lake = 'd9cfbb', 'f0e8d6', '3f7f94'
    rock = [('8f5f45', 'a8745a'), ('7b5340', '97674e')]
    n = 14
    arc = lambda r, z, push=0.: [(r*m.sin(a), -.95+push+r*m.cos(a), z) for a in [(-1+2*i/n)*.72 for i in range(n+1)]]
    # The face runs out towards its foot.
    rows = [arc(1.50, 0), arc(1.33, .22), arc(1.22, .50), arc(1.17, .90)]
    for a, b in zip(rows, rows[1:]):
        for i in range(n):
            M.face([wall, 'cfc4ae'][i % 2], a[i], a[i+1], b[i+1], b[i])
    crest, back = arc(1.19, .90), arc(1.09, .90)
    top, tback = arc(1.19, .94), arc(1.09, .94)
    M.join(light, crest, top, False)
    M.join('8c8579', top, tback, False)
    for i in range(n):
        M.face(lake, back[i], back[i+1], (back[i+1][0]*1.05, -1.02, .90), (back[i][0]*1.05, -1.02, .90))
    for x in (-.32, -.12, .12, .32):  # Intake towers in the lake.
        M.turned(x, -.25, 8, [(.88, .050, light), (1.0, .046, wall), (1.0, 0)])
    for e in S:
        for k, (u, w, d, y, h) in enumerate([(1.02, .62, 1.50, -.28, 1.0), (1.28, .55, 1.15, .30, .72), (.90, .30, .62, .42, .40)]):
            loft(M, e*u, y, [(0, w, d), (h*.45, w*.93, d*.94, e*.03), (h*.55, w*.84, d*.90, e*.04), (h*.985, w*.74, d*.86, e*.05)],
                 rock[k % 2][0], .2, rock[k % 2][1])
    for e in S:
        M.box(e*.50, .52, 0, .13, .16, .50, light, 0, 'b3a994')
        strips(M, e*.50, .52, .03, .10, .16, .50, 3, DARK, .5, 9)
    M.face('4d8c96', (-.42, .50, .002), (.42, .50, .002), (.42, .90, .002), (-.42, .90, .002))
    return M


def golden_gate():
    M = Mesh()
    red, light, dark = 'c1452c', 'dd6440', '8f3021'
    L = 1.9
    M.box(0, 0, .235, .275, .22, 2*L, red, 0, '7d7670')
    for e in S:
        M.box(e*.112, 0, .27, .292, .012, 2*L, light)
        for k in range(20):
            y = -L+k*L/10
            M.beam((e*.111, y, .24), (e*.111, y+L/20, .195), .012, dark)
            M.beam((e*.111, y+L/20, .195), (e*.111, y+L/10, .24), .012, dark)
        M.box(e*.111, 0, .188, .200, .014, 2*L, red)
    for e in S:
        y = e*1.02
        M.box(0, y, 0, .07, .36, .24, GREY, .09, PALE)
        for i in S:
            for z, t, w in [(.07, .30, .070), (.30, .53, .062), (.53, .74, .054), (.74, .985, .046)]:
                M.box(i*.128, y, z, t, w, w*1.35, red, 0, light, False)
                M.face(light, *[(i*.128+u*w*.22, y+w*.677, h) for u, h in ((-1, z), (1, z), (1, t), (-1, t))])
            M.box(i*.128, y, .985, 1, .055, .075, light)
        for z, h in [(.50, .045), (.70, .045), (.94, .05)]:
            M.box(0, y, z, z+h, .22, .045, light, 0, red)
        for z in (.09,):
            for i in S:
                M.beam((-i*.11, y, z), (i*.11, y, z+.10), .016, red)
        for i in S:
            x = i*.128
            curve = [(x, e*1.02*(1-t), .985-.68*(1-(1-t)**2)) for t in [k/9 for k in range(10)]]
            side = [(x, e*(1.02+(L-1.02)*t), .985-.70*t-.12*t*(1-t)) for t in [k/5 for k in range(6)]]
            for line in (curve, side):
                for p, q in zip(line, line[1:]):
                    M.beam(p, q, .020, light)
                    M.beam((x, q[1], .28), q, .006, red)
    return M


def head(M, x, y, z, s, skin, light, shade, turn=0., beard=False, glasses=False, hair=1.):
    c = m.cos(turn), m.sin(turn)
    P = lambda u, v, h: (x+s*(u*c[0]+v*c[1]), y+s*(-u*c[1]+v*c[0]), z+s*h)
    rows = [(-.62, .20, .30), (-.50, .30, .36), (-.22, .40, .40), (.08, .43, .42), (.16, .43, .37), (.36, .43, .42), (.62, .40, .36), (.80, .24, .16)]
    ring = lambda h, w, d: [P(w*u, d*v, h) for u, v in [(-1, -.2), (-.92, .45), (-.5, .9), (0, 1), (.5, .9), (.92, .45), (1, -.2)]]
    R = [ring(*r) for r in rows]
    for k, (a, b) in enumerate(zip(R, R[1:])):
        for i in range(6):
            tone = [shade, skin, light, light, skin, shade][i]
            if k == 0 or (k == 3):
                tone = shade if i in (0, 1, 4, 5) or k == 0 else skin
            if k >= 5:
                tone = [ROCK_D, shade, shade, shade, shade, ROCK_D][i]
            M.face(tone, a[i], a[i+1], b[i+1], b[i])
    M.face(shade, *R[-1])
    nose = [P(-.07, .40, .16), P(.07, .40, .16), P(.11, .42, -.13), P(-.11, .42, -.13)]
    tip = P(0, .60, -.10)
    for a, b, t in [(0, 1, light), (1, 2, skin), (2, 3, shade), (3, 0, light)]:
        M.face(t, nose[a], nose[b], tip)
    for e in S:
        M.face(ROCK_D, P(e*.11, .425, .15), P(e*.31, .345, .14), P(e*.30, .345, .04), P(e*.12, .425, .03))
        M.beam(P(e*.08, .43, .20), P(e*.34, .34, .18), s*.07, light, caps=True)
        for k in range(3):
            M.beam(P(e*.42*hair, -.05, .50-k*.24), P(e*.44*hair, .06, .34-k*.24), s*.16, shade, caps=True)
        if glasses:
            M.beam(P(e*.10, .47, .10), P(e*.32, .38, .10), s*.035, light)
    M.beam(P(-.15, .41, -.29), P(.15, .41, -.29), s*.05, ROCK_D)
    if beard:
        ball(M, *P(0, .22, -.52), s*.27, 8, shade, sz=.95)


def mount_rushmore():
    M = Mesh()
    stone, light, shade = 'c2b29b', 'ddcfb8', '94846f'
    # Boulders rather than one block.
    for x, y, w, d, h, c in [(-1.05, -.10, .70, .62, .60, 0), (-.62, -.16, .80, .62, .86, 1), (-.12, -.20, .80, .58, .90, 0),
                             (.42, -.20, .82, .60, .84, 1), (.95, -.10, .78, .64, .66, 0), (-.25, -.30, 1.4, .44, .78, 1),
                             (.55, .20, .95, .50, .17, 1), (-.45, .24, 1.25, .52, .19, 0)]:
        loft(M, x, y, [(0, w, d), (h*.5, w*.90, d*.9, .02), (h*.86, w*.78, d*.8, -.02), (h, w*.50, d*.5)],
             [ROCK, 'a69580'][c], .26, ROCK_L)
    for x, y, z, s, t, kw in [(-.74, .12, .60, .48, .12, {}), (-.24, .06, .62, .45, .18, dict(hair=.95)),
                              (.23, .00, .60, .42, .0, dict(glasses=True)), (.72, .12, .56, .47, -.25, dict(beard=True))]:
        head(M, x, y, z, s, stone, light, shade, t, **kw)
    for k, (x, y, r) in enumerate([(-.9, .46, .10), (-.55, .54, .12), (-.15, .50, .09), (.2, .53, .11), (.62, .50, .12), (.95, .40, .10)]):
        loft(M, x, y, [(0, r*2, r*1.5), (r*.7, r*1.6, r*1.2), (r*1.2, r*.8, r*.6)], [ROCK_L, ROCK][k % 2], .3)
    for x, y in [(-1.2, .36), (-1.02, .50), (.40, .62), (1.12, .42), (1.25, .28), (-.36, .66)]:
        M.turned(x, y, 6, [(0, .055, LEAF_D), (.15, 0)])
    top = max(p[2] for f in M.faces for p in f)
    return M


def lenin(M, z, s, colour, shade):
    person(M, 0, 0, z, s, colour, shade, [((.09, 0, .77), (.36, .10, .98), .075, .055), ((-.10, 0, .77), (-.13, .06, .46), .085, .07)])
    M.join(shade, rect(0, 0, z+s*.28, s*.27, s*.22, s*.05), rect(0, 0, z+s*.70, s*.24, s*.17, s*.04))


def palace_of_soviets():
    M = Mesh()
    M.depth = .85
    wall, light, rib = 'dccbad', 'f3e7cd', 'b39a78'
    M.box(0, 0, 0, .035, .92, .80, STONE, .05, CREAM)
    M.box(0, 0, .035, .125, .74, .62, wall, .04, light)
    strips(M, 0, 0, .045, .115, .66, .62, 17, rib, .45, 13)
    M.box(0, .345, .035, .10, .46, .12, wall, 0, light)
    strips(M, 0, .345, .042, .092, .46, .12, 13, rib, .45, 3)
    z = .125
    for r, h in [(.255, .125), (.212, .115), (.172, .105), (.135, .095), (.103, .085)]:
        n = 24
        M.turned(0, 0, n, [(z, r, wall), (z+h-.012, r*.975, light), (z+h-.012, r*1.02, light), (z+h, r*1.02, light), (z+h, r*.6)])
        for k in range(n):
            a = k*m.tau/n
            c, s = m.cos(a), m.sin(a)
            M.beam((r*1.005*c, r*1.005*s, z), (r*.985*c, r*.985*s, z+h-.012), r*.085, rib)
        z += h
    M.turned(0, 0, 12, [(z, .075, wall), (z+.04, .068, light), (z+.05, .072, light), (z+.05, 0)])
    z += .05
    lenin(M, z, .285, 'b9bdb9', '8f9592')
    return M


def star(M, x, y, z, r, colour):
    p = [(x+(r if k % 2 == 0 else r*.42)*m.sin(k*m.pi/5), y, z+(r if k % 2 == 0 else r*.42)*m.cos(k*m.pi/5)) for k in range(10)]
    for e in S:
        for i in range(10):
            M.face(colour, p[i-1], p[i], (x, y+e*r*.25, z))


def moscow_university():
    M = Mesh()
    M.depth = 0.8
    wall, light, pane, roof = 'dbc7a2', 'f2e6cb', '7d7566', '9c5a44'

    def block(x, y, z, t, w, d, n, k, top=light):
        M.box(x, y, z, t, w, d, wall, 0, top, False)
        strips(M, x, y, z+.012, t-.012, w, d, n, pane, .40, k)
        M.box(x, y, t-.008, t+.004, w+.012, d+.012, light)
    M.box(0, 0, 0, .02, 1.62, .66, STONE, 0, 'cdbb98')
    for e in S:
        block(e*.60, .02, .02, .20, .30, .22, 9, 6)
        block(e*.38, 0, .02, .25, .16, .16, 5, 4)
        # Side towers with clocks, turrets and small spires.
        block(e*.72, 0, .20, .33, .13, .13, 4, 4)
        for i, j in CORNERS:
            M.turned(e*.72+i*.05, j*.05, 6, [(.33, .016, light), (.37, .012, wall), (.395, 0)])
        M.turned(e*.72, 0, 8, [(.33, .055, wall), (.37, .045, light), (.385, .025, GOLD), (.45, 0)])
        M.turned(e*.72, .068, 10, [(.285, .0, light)])
        block(e*.60, .20, .02, .13, .12, .20, 4, 6)
    block(0, 0, .02, .36, .42, .24, 13, 7)
    block(0, 0, .36, .50, .30, .20, 9, 6)
    block(0, 0, .50, .62, .20, .16, 7, 5)
    block(0, 0, .62, .70, .13, .12, 5, 4)
    for z, w, d in [(.36, .36, .20), (.50, .25, .165), (.62, .165, .13)]:
        for i, j in CORNERS:
            M.turned(i*w/2, j*d/2, 6, [(z, .018, light), (z+.05, .013, wall), (z+.085, 0)])
    M.turned(0, 0, 8, [(.70, .056, light), (.745, .050, wall), (.755, .055, light), (.775, .034, GOLD), (.955, .006, GOLD), (.955, 0)])
    star(M, 0, 0, .972, .028, 'f4c95a')
    M.box(0, .16, .02, .11, .22, .10, light, 0, CREAM)
    for k in range(7):
        x = -.09+k*.03
        M.box(x, .222, .02, .10, .012, .012, WHITE)
    return M


def anitkabir():
    M = Mesh()
    M.depth = 0.58
    wall, light, shade = 'd8b877', 'f0d9a4', '7a6238'
    M.box(0, 0, 0, .12, 3.0, 2.5, STONE, 0, 'dcccae')
    M.box(0, -.16, .12, .24, 2.45, 1.75, 'cdb68c', 0, light)
    for k in range(8):  # The stairs.
        M.box(0, 1.02-k*.045, .10, .115+.0155*(k+1), 1.30, .10, light if k % 2 else 'dcc592', 0, light, False)
    M.box(0, -.16, .24, .88, 1.55, 1.02, wall, 0, light)
    M.box(0, -.16, .24, .30, 2.18, 1.52, light)
    for l in range(4):
        F = facade(0, -.16, l*m.pi/2)
        w, d, n = [(2.02, 1.36, 8), (1.36, 2.02, 6)][l % 2]
        for i in range(n):
            u = -w/2+i*w/(n-1)
            x, y, _ = F(u, d/2, 0)
            M.box(x, y, .30, .80, .13, .13, light, 0, light, False)
        a = (.51, .775)[l % 2]
        for i in range(n-1):
            u = -w/2*.72+i*w*.72/(n-2)
            M.face(shade, F(u-.05, a+.002, .32), F(u+.05, a+.002, .32), F(u+.05, a+.002, .72), F(u-.05, a+.002, .72))
    M.box(0, -.16, .80, .90, 2.20, 1.54, wall, 0, light)
    M.box(0, -.16, .90, .925, 2.26, 1.60, light, 0, 'cdb68c')
    M.box(0, -.16, .925, 1, 1.50, .98, wall, 0, light)
    return M


def atomium():
    M = Mesh()
    steel, light, dark = 'b4c1c9', 'eef4f6', '7d8b94'
    r = .092
    # A cube standing on a corner.
    a = np.array([[1, 1, 1], [1, -1, 0], [1, 1, -2]])/np.sqrt([[3], [2], [6]])
    turn = m.pi/6+.28
    c, s = m.cos(turn), m.sin(turn)
    k = (1-2*r)/m.sqrt(3)
    at = {}
    for v in np.ndindex(2, 2, 2):
        up, x, y = a@(np.array(v)*k)
        at[v] = np.array([x*c-y*s, x*s+y*c, up+r])
    mid = sum(at.values())/8
    M.turned(0, 0, 14, [(0, .24, GREY), (.02, .23, PALE), (.02, .13, light), (.05, .12, steel), (.05, 0)])
    for v, p in at.items():
        for i in range(3):
            if not v[i]:
                w = list(v)
                w[i] = 1
                M.beam(p, at[tuple(w)], .030, dark)
        M.beam(p, mid, .030, steel)
        ball(M, *p, r, 12, steel, light)
    ball(M, *mid, r, 12, steel, light)
    for i in range(3):  # The three legs under the lower balls.
        v = [0, 0, 0]
        v[i] = 1
        p = at[tuple(v)]
        for e in S:
            q = np.array([p[0]*1.05+e*.05*p[1], p[1]*1.05-e*.05*p[0], 0])
            M.beam(q, p-[0, 0, r*.8], .018, dark)
    return M


def great_hall():
    M = Mesh()
    M.depth = 0.55
    wall, light, eave, shade = 'e5cf9f', 'f8ebcb', 'd29a3c', '7d6844'
    M.box(0, 0, 0, .10, 7.2, 2.7, STONE, 0, CREAM)

    def wing(x, y, w, d, t, n):
        M.box(x, y, .10, t, w, d, wall, 0, light)
        strips(M, x, y, .20, t-.14, w-.1, d, n, shade, .45, max(3, int(n*d/w)))
        M.box(x, y, t-.08, t, w+.10, d+.10, eave, 0, '6d9a86')
        M.box(x, y, t, t+.035, w+.05, d+.05, light, 0, 'c9b98f')
    wing(0, -.45, 3.0, 1.4, .92, 16)
    for e in S:
        wing(e*2.45, -.1, 2.0, 1.9, .66, 11)
    wing(0, .25, 2.3, 1.2, .90, 12)
    M.box(0, .98, .10, .16, 2.3, .50, light)
    for k in range(12):
        x = -1.02+k*2.04/11
        M.turned(x, 1.08, 8, [(.16, .062, GREY), (.20, .050, light), (.74, .046, light), (.77, .06, light)])
    M.box(0, .98, .77, .88, 2.3, .40, wall, 0, light)
    M.box(0, .98, .88, .95, 2.42, .50, eave, 0, '6d9a86')
    M.box(0, 1.185, .80, .87, .20, .02, 'c33a2b', 0, GOLD)
    for k in range(3):
        M.box(0, 1.27+k*.035, 0, .09-.025*k, 2.3, .06, PALE)
    return M


def valley_of_the_fallen():
    M = Mesh()
    granite, light, shade = 'c9c3b5', 'e9e4d8', '9b9486'
    crag(M, 1.25, .84, .40, .26, 15, ROCK, 11, ROCK_L, -.1)
    for x, y, r in [(-.42, .10, .10), (-.28, -.16, .12), (.34, -.10, .13), (.46, .12, .09), (.12, .10, .08), (-.12, .14, .09)]:
        loft(M, x, y, [(0, r*2.2, r*1.8), (.12+r, r*1.9, r*1.5), (.20+r, r, r*.8)], ROCK_D, .28, ROCK)
    for a in range(12):
        x, y = .56*m.cos(a*.55+.4), .34*m.sin(a*.55+.4)
        M.turned(x, y, 6, [(0, .035, LEAF_D), (.10, 0)])
    # The esplanade and the curved arcade at the foot.
    M.box(0, .42, 0, .03, .86, .34, STONE, .03, light)
    n = 11
    arc = [(.34*m.sin(a), .23+.10*(1-m.cos(a))*2.2) for a in [(-1+2*i/n)*1.25 for i in range(n+1)]]
    for (x, y), (u, v) in zip(arc, arc[1:]):
        M.face(granite, (x, y, .03), (u, v, .03), (u, v, .12), (x, y, .12))
        M.face(shade, ((2*x+u)/3, (2*y+v)/3+.003, .03), ((x+2*u)/3, (y+2*v)/3+.003, .03),
               ((x+2*u)/3, (y+2*v)/3+.003, .092), ((2*x+u)/3, (2*y+v)/3+.003, .092))
        M.face(light, (x, y, .12), (u, v, .12), (u, v-.05, .12), (x, y-.05, .12))
    loft(M, 0, -.1, [(.36, .24, .22), (.44, .16, .15), (.47, .15, .14)], granite, .1, light)
    M.box(0, -.1, .47, 1, .056, .056, light, 0, WHITE)
    M.box(0, -.1, .80, .852, .30, .050, light, 0, WHITE)
    M.face(granite, (-.010, -.0715, .47), (.010, -.0715, .47), (.010, -.0715, .99), (-.010, -.0715, .99))
    return M


def national_congress():
    M = Mesh()
    M.depth = 0.72
    white, shade, pane = 'fbf9f3', 'd9d5cb', '5f7480'
    M.box(0, 0, 0, .12, 2.3, .95, '6f8f58', 0, '86a56a')
    M.box(0, .02, .12, .17, 2.1, .78, pane)
    M.box(0, .02, .17, .20, 2.2, .86, white, 0, white)
    for e in S:
        M.box(e*.095, -.16, .20, 1, .11, .30, white, 0, shade)
        for s in S:
            M.face(pane, *[(e*.095+u, -.16+s*.1515, z) for u, z in ((-.046, .22), (.046, .22), (.046, .985), (-.046, .985))])
        for k in range(1, 14):
            for s in S:
                M.face(white, *[(e*.095+u, -.16+s*.153, z) for u, z in ((-.046, .22+k*.055), (.046, .22+k*.055), (.046, .228+k*.055), (-.046, .228+k*.055))])
    M.box(0, -.16, .56, .62, .10, .08, white)
    # The Senate's dome and the Chamber's bowl.
    M.turned(-.56, .06, 24, [(.20, .27, white), (.25, .25, white), (.30, .20, white), (.335, .12, white), (.35, 0)])
    M.turned(.60, .06, 24, [(.20, .19, shade), (.24, .25, shade), (.30, .33, white), (.355, .385, white), (.365, .385, white), (.345, .33, 'e9e6dd'), (.33, 0)])
    M.join(white, [(-.10, .44, .20), (.10, .44, .20)], [(-.10, .80, .005), (.10, .80, .005)], False)
    M.box(0, .63, 0, .01, 1.8, .34, '5d93a6')
    return M


def gateway_arch():
    M = Mesh()
    steel, light, dark = 'c3ccd1', 'f1f5f6', '8d999f'
    n = 26
    w, b = .5, 2.2
    pts = []
    for i in range(n+1):
        u = -1+2*i/n
        x = u*w
        z = 1-(m.cosh(b*u)-1)/(m.cosh(b)-1)
        # Outward normal of the curve.
        g = -(b*m.sinh(b*u)/(m.cosh(b)-1))/w
        q = np.array([-g, 1.])/m.hypot(g, 1)
        s = .024+.062*(1-z)
        pts.append((x, z, q, s))
    ring = [[(x+q[0]*s*.6, 0+e*s, max(z+q[1]*s*.6-.0144, 0)) for e in S]+[(x-q[0]*s, 0, max(z-q[1]*s, 0))] for x, z, q, s in pts]
    for a, c in zip(ring, ring[1:]):
        M.face(light, a[0], a[1], c[1], c[0])
        M.face(steel, a[1], a[2], c[2], c[1])
        M.face(dark, a[2], a[0], c[0], c[2])
    M.box(0, .02, 0, .012, 1.34, .30, '7f9a5f', .05, '93ad70')
    return M


def motherland_calls():
    M = Mesh()
    stone, shade, blade = 'cfc9bb', 'a29c8e', 'dfe6e8'
    crag(M, 1.05, .72, .26, .32, 16, LEAF_D, 7, LEAF)
    M.box(0, 0, .25, .285, .22, .18, GREY, .02, PALE)
    s, z = .46, .285
    loft(M, 0, 0, [(z, .13, .15, -.03), (z+.12, .11, .10, -.015), (z+.24, .085, .075), (z+.31, .115, .08, .005), (z+.365, .10, .07, .01), (z+.385, .035, .035, .012)], stone)
    for u in (-.035, 0, .035):
        M.beam((u-.03, .078, z), (u*.6, .038, z+.24), .010, shade)
    # The dress and the scarf fly back.
    for a, b, c in [((-.05, 0, z+.02), (-.19, -.05, z+.05), (-.03, 0, z+.20)), ((-.04, 0, z+.33), (-.23, -.06, z+.27), (-.03, 0, z+.25)),
                    ((-.04, 0, z+.36), (-.25, -.04, z+.38), (-.04, 0, z+.29))]:
        M.face(shade, a, b, c)
        M.face(stone, (a[0], a[1]+.012, a[2]), (b[0], b[1]+.012, b[2]), (c[0], c[1]+.012, c[2]))
    ball(M, .014, .005, z+.42, .033, 8, stone, sz=1.2)
    M.beam((-.01, -.02, z+.43), (-.045, -.03, z+.38), .035, shade, caps=True)
    M.beam((.045, 0, z+.35), (.115, .02, z+.47), .038, stone, .026, True)
    M.beam((-.04, 0, z+.35), (-.20, .03, z+.375), .038, stone, .024, True)
    M.beam((.112, .02, z+.46), (.215, .02, .995), .022, blade, .006, True)
    M.beam((.088, .02, z+.478), (.150, .02, z+.462), .014, shade, caps=True)
    return M


def sydney_opera():
    M = Mesh()
    tile, light, edge, glass, stone = 'efe8d6', 'fffaee', 'cbbf a6'.replace(' ', ''), '4f4038', 'c39a80'
    M.box(0, 0, 0, .10, 3.0, 1.42, stone, .22, 'd8b59b')
    M.box(-.05, -.04, .10, .20, 2.62, 1.14, 'b98f76', .2, 'd3ad92')

    def shell(x, y, way, s, back, front, h, wide):
        """Two curved leaves from a ridge, which climbs from the ground behind to a point that leans forward."""
        P = lambda p: (x+way*s*p[0], y+s*p[1], .20+s*p[2])
        n = 7
        ridge = [np.array([-back+(back+front)*m.sin(q*m.pi/2)**1.25*1., 0, h*(1-(1-q)**1.7)]) for q in [k/n for k in range(n+1)]]
        for e in S:
            foot = np.array([front*.34, e*wide, 0.])
            rows = []
            for t in [k/n for k in range(n+1)]:
                rows.append([r*(1-t)+foot*t+np.array([-.05*back, e*wide*.46, h*.20*(k/n)])*m.sin(m.pi*t)*(.35+.65*k/n) for k, r in enumerate(ridge)])
            for i, (a, b) in enumerate(zip(rows, rows[1:])):
                for k in range(n):
                    M.face([tile, light][(i+k) % 2], *map(P, (a[k], a[k+1], b[k+1], b[k])))
            mouth = [r[-1] for r in rows]
            for a, b in zip(mouth, mouth[1:]):
                M.beam(P(a), P(b), s*.035, edge)
                M.face(glass, P(a*.94), P(b*.94), P((front*.30, 0, 0)))
    for y, k in [(-.24, 1.), (.26, .80)]:
        for x, way, s, back, front, h, w in [(.62, 1, .80, .55, .42, .62, .30), (.18, 1, 1.0, .52, .46, .80, .33), (-.24, 1, .72, .40, .34, .70, .32),
                                             (-.66, -1, .74, .52, .36, .62, .32)]:
            shell(x*k-.04, y, way, s*k, back, front, h, w)
    shell(-1.12, .34, -1, .36, .5, .36, .6, .32)
    shell(-.98, .34, 1, .30, .5, .36, .6, .32)
    for k in range(4):
        M.box(-1.44-k*.03, 0, 0, .09-.02*k, .05, 1.0, 'd8b59b')
    return M


def cn_tower():
    M = Mesh()
    concrete, light, shade, pod = 'c9c6bd', 'e8e6df', '9b988f', 'dfe3e4'
    M.box(0, 0, 0, .012, .30, .26, GREY, .07, PALE)
    for k in range(3):
        a = k*m.tau/3+m.pi/2
        c, s = m.cos(a), m.sin(a)
        rows = [(.012, .088, .030), (.10, .062, .026), (.25, .044, .022), (.45, .032, .018), (.615, .025, .016)]
        R = [[(c*u-s*v, s*u+c*v, z) for u, v in ((0, -w), (r, -w*.7), (r, w*.7), (0, w))] for z, r, w in rows]
        for p, q in zip(R, R[1:]):
            M.join([concrete, light, shade][k], p, q, False)
    M.turned(0, 0, 18, [(.585, .024, light), (.605, .058, pod), (.622, .066, pod), (.630, .062, GLASS), (.640, .062, light), (.644, .060, GLASS),
                        (.655, .058, light), (.660, .050, 'c8513a'), (.668, .044, light), (.676, .020, concrete), (.80, .013, light), (.806, .025, GLASS),
                        (.818, .025, light), (.826, .013, WHITE), (.87, .010, 'c8513a'), (.90, .009, WHITE), (.94, .007, 'c8513a'), (1, 0)])
    return M


def petronas_towers():
    M = Mesh()
    steel, light, pane = 'b7c3c6', 'e6edee', '6f8890'
    M.box(0, 0, 0, .045, .74, .28, PALE, .05, GREY)
    strips(M, 0, 0, .010, .036, .62, .28, 15, pane, .5, 7)
    for e in S:
        x = e*.20
        n = 16
        z = .05
        for t, r in [(.50, .098), (.62, .088), (.71, .074), (.77, .058), (.82, .042)]:
            # An eight-pointed star in plan.
            star8 = lambda h, r: [(x+r*(1 if k % 2 else .88)*m.cos((k+.5)*m.tau/n), r*(1 if k % 2 else .88)*m.sin((k+.5)*m.tau/n), h) for k in range(n)]
            bands = max(2, round((t-z)/.03))
            for b in range(bands):
                a, c = z+(t-z)*b/bands, z+(t-z)*(b+1)/bands
                M.join(pane, star8(a, r*.975), star8(a+(c-a)*.55, r*.975))
                M.join(light if b % 2 else steel, star8(a+(c-a)*.55, r), star8(c, r))
            M.face(light, *star8(t, r))
            z = t
        M.turned(x, 0, 10, [(.82, .032, steel), (.86, .022, light), (.885, .010, steel), (.93, .007, light), (.935, .013, light), (.95, .013, steel), (.955, .005, steel), (1, 0)])
        M.turned(x+e*.105, -.02, 10, [(.05, .050, steel), (.40, .050, light), (.41, .054, light), (.41, 0)])
    for z in (.385, .408):
        M.box(0, 0, z, z+.014, .23, .040, light, 0, steel)
    for e in S:
        M.beam((e*.105, 0, .27), (0, 0, .385), .014, light)
    return M


def burj_khalifa():
    M = Mesh()
    steel, light, pane = 'a9b7bf', 'dde6ea', '74889a'
    M.box(0, 0, 0, .012, .34, .30, 'cbbfa5', .08, 'dccfb2')
    # Three wings that step back one after another, around a core.
    for k in range(3):
        a = k*m.tau/3-m.pi/2
        c, s = m.cos(a), m.sin(a)
        reach = [.132, .114, .097, .080, .064, .050]
        tops = [.17+.045*k, .30+.045*k, .42+.04*k, .53+.035*k, .62+.03*k, .69+.025*k]
        z0 = .012
        for r, t in zip(reach, tops):
            w = .026
            plan = lambda h, g=0.: [(c*u-s*v, s*u+c*v, h) for u, v in ((0, -w-g), (r-.015+g, -w-g), (r+g, -w*.45), (r+g, w*.45), (r-.015+g, w+g), (0, w+g))]
            for g in range(3):
                u, v = z0+(t-z0)*g/3, z0+(t-z0)*(g+1)/3
                M.join([steel, 'b8c5cc'][g % 2], plan(u), plan(v), False)
                M.join(light, plan(v-.006, .002), plan(v, .002), False)
            for y in (-.45, .45):
                M.beam((c*(r+.002)-s*w*y, s*(r+.002)+c*w*y, z0), (c*(r+.002)-s*w*y, s*(r+.002)+c*w*y, t), .005, pane)
            M.face(light, *plan(t))
            z0 = t
    M.turned(0, 0, 9, [(.60, .040, steel), (.76, .036, light), (.765, .032, steel), (.81, .030, light), (.815, .022, steel), (.86, .020, light),
                       (.865, .012, steel), (.92, .009, light), (.925, .005, steel), (1, 0)])
    return M


ALL = [cristo_redentor, empire_state, hoover_dam, golden_gate, mount_rushmore, palace_of_soviets, moscow_university, anitkabir, atomium,
       great_hall, valley_of_the_fallen, cristo_rei, national_congress, gateway_arch, motherland_calls, sydney_opera, cn_tower,
       petronas_towers, burj_khalifa]


def settle(M):
    p = np.array(M.faces, dtype=float)
    lo, hi = p.min((0, 1)), p.max((0, 1))
    p -= [(lo[0]+hi[0])/2, (lo[1]+hi[1])/2, lo[2]]
    M.faces = [tuple(map(tuple, f)) for f in p]
    return M


if __name__ == '__main__':
    OUT.mkdir(parents=True, exist_ok=True)
    for build in ALL:
        settle(build()).save(build.__name__)
