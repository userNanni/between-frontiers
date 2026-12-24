"""The landmarks that stood already in 1925, beyond the first three, all drawn by hand here: no model
of others. Writes `assets/map/models/<key>.mesh`; the tools are those of `landmarks.py` and
`monuments.py`."""
import math as m
from landmarks import *
from monuments import GREY, LEAF, PALE, WHITE, ball, loft, settle, strips


def arc(a, spring, n=8):
    """A round arch `a` either way, from its springing on one side to the other."""
    return [(-a*m.cos(i*m.pi/n), spring+a*m.sin(i*m.pi/n)) for i in range(n+1)]


def gate(M, F, a, spring, half, z, top, deep, colour, inside):
    """One side of a building with a round arch cut through it, `deep` inwards."""
    for e in S:
        M.face(colour, F(e*a, 0, z), F(e*half, 0, z), F(e*half, 0, top), F(e*a, 0, top))
    curve = arc(a, spring)
    M.join(colour, [F(u, 0, h) for u, h in curve], [F(u, 0, top) for u, _ in curve], False)
    line = [(-a, z), *curve, (a, z)]
    M.join(inside, [F(u, 0, h) for u, h in line], [F(u, -deep, h) for u, h in line], False)


def recess(M, F, u, v, z, w, h, colour, n=4):
    """A round-headed opening drawn on a wall."""
    M.face(colour, F(u-w/2, v, z), F(u+w/2, v, z), *[F(u-x, v, k) for x, k in arc(w/2, z+h-w/2, n)])


def statue_of_liberty():
    M = Mesh()
    M.depth = .8
    copper, light, shade = '79ab95', '9cc7b0', '558a78'
    # The old star fort, then the pedestal.
    star = lambda r, z: [(r*k*m.cos(i*m.pi/11+.14), r*k*m.sin(i*m.pi/11+.14), z) for i in range(22) for k in [(1, .74)[i % 2]]]
    M.join('a8957a', star(.36, 0), star(.35, .055))
    M.face(LEAF, *star(.35, .055))
    M.box(0, 0, .05, .085, .36, .36, STONE, .02, CREAM)
    M.box(0, 0, .085, .125, .29, .29, 'c5a77e', .01, CREAM)
    M.join(STONE, rect(0, 0, .125, .235, .235), rect(0, 0, .40, .185, .185))
    M.box(0, 0, .40, .425, .225, .225, CREAM, 0, WHITE)
    M.box(0, 0, .425, .46, .165, .165, STONE, 0, CREAM)
    for l in range(4):
        F = facade(0, 0, l*m.pi/2)
        for u in (-.043, 0, .043):  # The loggia.
            M.face('5c4c3a', F(u-.014, .1045, .27), F(u+.014, .1045, .27), F(u+.014, .0985, .365), F(u-.014, .0985, .365))
        M.face('5c4c3a', F(-.018, .1185, .127), F(.018, .1185, .127), F(.018, .1155, .19), F(-.018, .1155, .19))
    z = .46
    loft(M, 0, 0, [(z, .150, .130), (z+.10, .128, .112), (z+.20, .118, .096), (z+.265, .128, .085, 0, .004),
                   (z+.295, .100, .070, 0, .004), (z+.308, .04, .04, 0, .006)], copper)
    for i, u in enumerate((-.052, -.030, -.008, .014, .036, .056)):  # The folds.
        M.beam((u, .066, z), (u*.8+.006, .050, z+.235), .011, (light, shade)[i % 2])
    M.beam((.055, .040, z+.27), (-.045, .058, z+.10), .026, light, .016, True)
    ball(M, 0, .008, z+.342, .032, 8, copper, sz=1.2)
    M.beam((0, .036, z+.345), (0, .036, z+.325), .012, light, caps=True)
    M.turned(0, .006, 10, [(z+.352, .034, light), (z+.366, .038, light), (z+.368, .0)])
    for i in range(7):  # The seven rays.
        a = (i-3)*.47
        c, s = m.sin(a), m.cos(a)
        M.beam((c*.030, .012, z+.362+s*.004), (c*.088, .020, z+.372+s*.052), .013, light, .003)
    # Her right hand holds the torch up, her left the tablet.
    M.beam((-.050, 0, z+.268), (-.082, 0, z+.375), .046, copper, .034, True)
    M.beam((-.082, 0, z+.365), (-.086, 0, z+.455), .032, copper, .022, True)
    M.turned(-.086, 0, 8, [(z+.445, .007, shade), (z+.468, .012, light), (z+.474, .026, shade), (z+.482, .026, copper),
                           (z+.483, .013, GOLD), (z+.505, .016, 'f6c65c'), (z+.54, 0)])
    M.beam((.055, .004, z+.265), (.088, .030, z+.195), .038, copper, .030, True)
    M.beam((.088, .030, z+.195), (.062, .068, z+.198), .028, copper, .022, True)
    M.beam((.082, .062, z+.165), (.098, .046, z+.265), .040, light, caps=True)
    return M


def colosseum():
    M = Mesh()
    M.depth = .8
    wall, light, inner, dark = 'd3b489', 'ecd6ae', 'b89468', '6a4c34'
    n, a, b = 48, 1.95, 1.62
    def p(i, k, z):
        t = i*m.tau/n
        return a*k*m.cos(t), b*k*m.sin(t), z
    def openings(i, k, levels, out):
        for z, h in levels:
            q = lambda u, v: tuple(x+(y-x)*u for x, y in zip(p(i, k+out, v), p(i+1, k+out, v)))
            M.face(dark, q(.24, z), q(.76, z), q(.76, z+h*.7), q(.62, z+h*.94), q(.5, z+h), q(.38, z+h*.94), q(.24, z+h*.7))
    M.join('a98a63', [p(i, 1.06, 0) for i in range(n)], [p(i, 1.05, .035) for i in range(n)])
    M.face('cbb58e', *[p(i, 1.05, .035) for i in range(n)])
    tall = lambda i: 23 <= i % n < 46  # What is left of the outer wall, on the north.
    for i in range(n):
        # The inner wall of two storeys goes all round, broken at the top.
        h = .55+(.035, .0, .05, -.03, .02)[i*7 % 5]
        M.face(wall, p(i, .90, .03), p(i+1, .90, .03), p(i+1, .90, h), p(i, .90, h))
        M.face(light, p(i, .90, h), p(i+1, .90, h), p(i+1, .81, h), p(i, .81, h))
        M.face(inner, p(i, .81, h), p(i+1, .81, h), p(i+1, .81, .44), p(i, .81, .44))
        for j in (i, i+1):
            M.face(inner, p(j, .90, .44), p(j, .81, .44), p(j, .81, h), p(j, .90, h))
        openings(i, .90, [(.05, .19), (.30, .19)], .003)
        # The seats go down in steps, worn to their vaults.
        for (k, z), (l, y), c in [((.81, .44), (.70, .36), wall), ((.70, .30), (.58, .22), light), ((.58, .15), (.47, .09), wall)]:
            c = inner if (i*5+int(k*100)) % 7 < 2 else c
            M.face(c, p(i, k, z), p(i+1, k, z), p(i+1, l, y), p(i, l, y))
            M.face(dark, p(i, l, y), p(i+1, l, y), p(i+1, l, y-.06), p(i, l, y-.06))
        M.face('c8a878', p(i, .47, .09), p(i+1, .47, .09), p(i+1, .45, .036), p(i, .45, .036))
        if tall(i):
            top = 1 if 25 <= i % n < 44 else .78 if 24 <= i % n < 45 else .53
            M.face(wall, p(i, 1, .03), p(i+1, 1, .03), p(i+1, 1, top), p(i, 1, top))
            M.face(inner, p(i, .95, .03), p(i+1, .95, .03), p(i+1, .95, top), p(i, .95, top))
            M.face(light, p(i, 1, top), p(i+1, 1, top), p(i+1, .95, top), p(i, .95, top))
            for j in (i, i+1):
                M.face(light, p(j, .95, .03), p(j, 1, .03), p(j, 1, top), p(j, .95, top))
            rows = [(z, .18) for z in (.05, .29, .53) if z+.2 < top]
            openings(i, 1, rows, .003)
            openings(i, .95, [r for r in rows if r[0] > .4], -.003)
            for z in (.26, .50, .75, .97):
                if z < top:
                    M.face(light, p(i, 1.008, z), p(i+1, 1.008, z), p(i+1, 1.008, z+.022), p(i, 1.008, z+.022))
                    M.face(light, p(i, .943, z), p(i+1, .943, z), p(i+1, .943, z+.022), p(i, .943, z+.022))
            if top == 1 and i % 2:
                for out in (1.004, .945):
                    q = [p(i+u, out, z) for u, z in [(.35, .83), (.65, .83), (.65, .90), (.35, .90)]]
                    M.face(dark, *q)
    # The arena lies open to the cells below.
    M.face('9c7c58', *[p(i, .45, .037) for i in range(n)])
    for k in range(-4, 5):
        w = .86*m.sqrt(1-(k*.15/.74)**2)
        for e in S:
            M.box(e*w*.52, k*.15, .037, .085, w*.90, .045, wall, 0, light, False)
    return M


def giza_pyramids():
    M = Mesh()
    M.depth = .66
    sun, warm, dusk = 'e3c083', 'd3ab6c', 'c1975b'
    def pyramid(x, y, side, h, n, cap=None):
        """In courses, a little ragged; the second one keeps its casing at the top."""
        for k in range(n):
            a, b = k/n, (k+1)/n
            low, high = (rect(x, y, h*t, side*(1-t)+e, side*(1-t)+e) for t, e in ((a, 0), (b, .035*(k < n-1))))
            old = cap is None or a < cap
            M.join((sun, warm, 'dab577', dusk, warm)[k % 5] if old else 'f6e9cd', low, high)
            if old and k < n-1:
                M.join(sun, high, rect(x, y, h*b, side*(1-b), side*(1-b)))
    pyramid(.86, -.80, 1.66, 1, 14)
    pyramid(-.52, .20, 1.55, .985, 14, .78)
    pyramid(-1.50, 1.16, .80, .50, 8)
    for i in range(3):
        pyramid(-1.76+i*.27, 1.86, .22, .15, 3)
        pyramid(1.93, -1.02+i*.34, .23, .16, 3)
    # The Sphinx looks east, before the causeway of the second pyramid.
    x, y = 1.02, 1.02
    M.box(x, y, 0, .035, .92, .40, dusk, .04, warm)
    loft(M, x-.04, y, [(.03, .56, .20), (.12, .54, .18), (.165, .46, .12)], warm, .3, sun)
    for e in S:
        M.box(x+.30, y+e*.065, .03, .075, .30, .055, warm, .01, sun, False)
    loft(M, x+.17, y, [(.14, .15, .15), (.22, .13, .19), (.30, .12, .17), (.335, .09, .11)], sun, .3, sun)
    M.box(x+.235, y, .20, .305, .03, .09, dusk, .01, warm)
    return M


def arc_de_triomphe():
    M = Mesh()
    M.depth = .6
    wall, light, shade, inside = 'dcc7a0', 'f3e4c3', 'b89c74', '9d835f'
    w, d, top = .45, .225, .72
    M.box(0, 0, 0, .02, 1.10, .74, 'b7a688', .05, 'c9b897')
    for l in range(4):
        half, out = ((w, d), (d, w))[l % 2]
        a, spring = ((.146, .435), (.082, .29))[l % 2]
        F = facade(0, 0, l*m.pi/2)
        G = lambda u, v, h, F=F, out=out: F(u, v+out, h)
        gate(M, G, a, spring, half, .02, top, (d, w-.146)[l % 2], wall, inside)
        # The frame of the arch, and the keystone.
        M.join(light, [G(u, .004, h) for u, h in arc(a+.004, spring)], [G(u*1.17, .004, spring+(h-spring)*1.17) for u, h in arc(a+.004, spring)], False)
        M.join(light, [G(u, .001, .02) for u in (-half, half)], [G(u, .02, .02) for u in (-half, half)], False)
        if l % 2 == 0:
            M.beam(G(0, .01, spring+a), G(0, .02, spring+a*1.22), .035, light, caps=True)
    # The groups of figures on the piers, with the panels above them.
    for e in S:
        F = facade(0, 0, 0 if e == 1 else m.pi)
        for i in S:
            u = i*.298
            x, y, _ = F(u, d+.012, 0)
            M.box(x, y, .02, .125, .235, .045, light, .005, WHITE, False)
            loft(M, x, F(u, d+.014, 0)[1], [(.125, .13, .04), (.20, .15, .06), (.30, .12, .05), (.37, .045, .035)], light, .3, WHITE)
            for k in (-.045, .0, .045):
                M.beam(F(u+k, d+.040, .13), F(u+k*.5, d+.036, .32), .014, shade)
            M.beam(F(u-i*.05, d+.03, .30), F(u+i*.055, d+.03, .375), .022, light, .010, True)
            M.face(shade, *[F(u+j*.085, d+.002, h) for j, h in [(-1, .47), (1, .47), (1, .575), (-1, .575)]])
            M.face(light, *[F(u+j*.075, d+.004, h) for j, h in [(-1, .48), (1, .48), (1, .565), (-1, .565)]])
    for z, t, g, c in [(.395, .415, .018, light), (.655, .67, .018, light), (.72, .745, .035, light), (.745, .765, .055, light)]:
        if t < .5:  # Broken by the arches.
            for i, j in CORNERS:
                M.box(i*.302, j*(d-.055), z, t, .306+g, .11+g*2, c, 0, light)
        else:
            M.box(0, 0, z, t, 2*w+2*g, 2*d+2*g, c, 0, light)
    M.box(0, 0, .765, .93, 2*w, 2*d, wall, 0, light, False)
    for l in range(4):  # The shields of the attic.
        F = facade(0, 0, l*m.pi/2)
        half, out, n = ((w, d, 9), (d, w, 5))[l % 2]
        for i in range(n):
            u = (i+.5)/n*2*half-half
            M.face(shade, *[F(u+.034*m.cos(k*m.pi/3), out+.003, .845+.045*m.sin(k*m.pi/3)) for k in range(6)])
    M.box(0, 0, .93, .955, 2*w+.05, 2*d+.05, light, 0, 'bfae8c')
    for z, t in [(.955, 1)]:
        for e in S:
            M.box(0, e*(d-.012), z, t, 2*w, .03, wall, 0, light, False)
            M.box(e*(w-.012), 0, z, t, .03, 2*d-.054, wall, 0, light, False)
    return M


def onion(M, x, y, z, r, h, n, one, two, twist=0.):
    """A bulb with stripes that may wind around it, and its gilt cross."""
    shape = [(0, .62), (.10, .86), (.24, 1), (.38, .94), (.52, .70), (.66, .40), (.82, .15), (1, .03)]
    ring = lambda j: [(x+r*shape[j][1]*m.cos((i+j*twist)*m.tau/n), y+r*shape[j][1]*m.sin((i+j*twist)*m.tau/n), z+h*shape[j][0]) for i in range(n)]
    for j in range(len(shape)-1):
        a, b = ring(j), ring(j+1)
        for i in range(n):
            M.face((one, two)[i % 2], a[i-1], a[i], b[i], b[i-1])
    M.beam((x, y, z+h*.97), (x, y, z+h+r*.62), r*.10, GOLD)
    M.beam((x-r*.2, y, z+h+r*.38), (x+r*.2, y, z+h+r*.38), r*.10, GOLD, caps=True)


def st_basil():
    M = Mesh()
    M.depth = .8
    brick, lit, white, roof, dark = 'b5503a', 'cb6b4d', 'f2e4cd', '5f8f68', '4a2a24'
    M.box(0, 0, 0, .05, .80, .76, 'cdb491', .13, 'd9c9ab')
    M.box(0, 0, .05, .155, .72, .68, brick, .13, lit)
    for l in range(4):  # The arcade of the gallery.
        F = facade(0, 0, l*m.pi/2)
        for i in range(5):
            recess(M, F, (i-2)*.098, (.342, .362)[l % 2], .06, .062, .078, white)
            recess(M, F, (i-2)*.098, (.344, .364)[l % 2], .06, .044, .066, dark)
    M.box(0, 0, .155, .17, .74, .70, white, .13, '4f7f5c')
    def chapel(x, y, r, z, h, n=8):
        """An eight-sided tower with white bands, rows of gables and a drum."""
        M.turned(x, y, n, [(.165, r, brick), (z*.62, r, white), (z*.62+.014, r*1.08, white), (z*.62+.02, r*.98, brick),
                           (z-.035, r*.96, white), (z-.02, r*1.10, white), (z-.012, r*1.02, roof), (z+.03, r*.66, white),
                           (z+.036, r*.62, brick), (z+h, r*.60, white), (z+h+.010, r*.74, white), (z+h+.012, r*.62)])
        for k in range(n):
            F = facade(x, y, k*m.tau/n)
            c = m.cos(m.pi/n)
            recess(M, F, 0, r*c+.002, .19, r*.36, z*.62-.215, white)
            recess(M, F, 0, r*c+.004, .195, r*.22, z*.62-.235, dark)
            recess(M, F, 0, r*c*.985+.002, z*.62+.03, r*.30, z*.38-.085, dark)
            M.face(white, F(-r*.36, r*c*1.04, z-.012), F(r*.36, r*c*1.04, z-.012), F(0, r*c*.88, z+.030))
            recess(M, F, 0, r*.62*c+.002, z+.042, r*.16, h*.75, dark)
    blue, green, gold, red = ('3f6fa8', 'f4efe2'), ('4b8f5c', 'e3c35a'), ('d79f3a', '3f7d62'), ('b8402f', 'efe2c8')
    for (x, y, r, z, h, R, H, c, n, w) in [
            (-.255, 0, .108, .395, .055, .090, .165, red, 16, .5), (.255, 0, .108, .395, .055, .090, .165, green, 16, .5),
            (0, -.245, .108, .41, .055, .092, .17, gold, 16, 0), (0, .245, .108, .37, .055, .090, .165, blue, 16, .5),
            (-.225, -.205, .074, .315, .045, .064, .12, green, 12, 0), (.225, -.205, .074, .315, .045, .064, .12, blue, 12, 0),
            (-.225, .205, .074, .29, .045, .064, .12, gold, 12, .5), (.225, .205, .074, .29, .045, .064, .12, red, 12, 0)]:
        chapel(x, y, r, z, h)
        onion(M, x, y, z+h+.008, R, H, n, *c, twist=w)
    # The tent of the middle church.
    M.turned(0, 0, 8, [(.165, .135, brick), (.42, .135, white), (.435, .150, white), (.445, .132, brick), (.56, .128, white),
                       (.575, .150, white), (.585, .138, roof), (.62, .108, lit), (.835, .032, white), (.842, .040, white), (.848, .030, brick), (.875, .030)])
    for k in range(8):
        F = facade(0, 0, k*m.pi/4)
        recess(M, F, 0, .125, .455, .040, .085, dark)
        M.face(white, F(-.046, .132, .582), F(.046, .132, .582), F(0, .110, .628))
        M.beam(F(.045, .100, .62), F(.0125, .030, .835), .008, white)
        recess(M, F, 0, .088, .655, .026, .05, dark)
    onion(M, 0, 0, .872, .042, .085, 12, GOLD, 'c98f2e')
    return M


def big_ben():
    M = Mesh()
    M.depth = .8
    wall, light, shade, slate, pane = 'cfa869', 'ecd09a', 'a37c47', '55616b', '3b434c'
    M.box(0, 0, 0, .02, .27, .27, 'b7a688', .02, 'c9b897')
    M.box(0, 0, .02, .055, .196, .196, shade, .008, light, False)
    M.box(0, 0, .055, .56, .172, .172, wall, .008, light, False)
    for l in range(4):
        F = facade(0, 0, l*m.pi/2)
        for u in (-.078, -.030, .030, .078):  # The buttresses, and the long windows between them.
            M.beam(F(u, .088, .03), F(u, .088, .56), .014 if abs(u) < .05 else .022, light)
        for u in (-.054, 0, .054):
            for k in range(5):
                M.face(pane, *[F(u+i*.008, .0875, .075+k*.097+h) for i, h in [(-1, 0), (1, 0), (1, .072), (-1, .072)]])
        for k in range(1, 5):
            M.beam(F(-.086, .088, .062+k*.097), F(.086, .088, .062+k*.097), .010, light)
        # The clock.
        M.face(GOLD, *[F(i*.080, .1055, h) for i, h in [(-1, .592), (1, .592), (1, .752), (-1, .752)]])
        M.face(shade, *[F(i*.075, .1065, h) for i, h in [(-1, .597), (1, .597), (1, .747), (-1, .747)]])
        disc = lambda r, v: [F(r*m.cos(i*m.tau/16), v, .672+r*m.sin(i*m.tau/16)) for i in range(16)]
        M.face('34404a', *disc(.072, .1075))
        M.face('fffaf0', *disc(.063, .1085))
        for i in range(12):
            c, s = m.cos(i*m.pi/6), m.sin(i*m.pi/6)
            M.beam(F(.048*c, .110, .672+.048*s), F(.060*c, .110, .672+.060*s), .006, '34404a')
        M.beam(F(0, .111, .672), F(-.030, .111, .694), .010, '1f262c', .006)
        M.beam(F(0, .111, .672), F(.014, .111, .725), .008, '1f262c', .004)
        for u in (-.066, -.033, 0, .033, .066):  # The belfry.
            recess(M, F, u, .0955, .775, .022, .050, pane)
    M.box(0, 0, .56, .585, .205, .205, light, .008, light)
    M.box(0, 0, .585, .758, .210, .210, wall, .010, light, False)
    M.box(0, 0, .758, .772, .224, .224, light, .010, light)
    M.box(0, 0, .772, .832, .190, .190, wall, .008, light, False)
    M.box(0, 0, .832, .842, .212, .212, GOLD, .010, light)
    for i, j in CORNERS:
        M.turned(i*.097, j*.097, 6, [(.758, .012, light), (.850, .012, GOLD), (.895, 0)])
    M.join(slate, rect(0, 0, .842, .196, .196), rect(0, 0, .902, .104, .104))
    for l in range(4):
        F = facade(0, 0, l*m.pi/2)
        for u in (-.03, .03):
            M.beam(F(u, .083, .856), F(u, .066, .884), .016, GOLD, .008, True)
    M.box(0, 0, .902, .930, .096, .096, GOLD, .008, light, False)
    strips(M, 0, 0, .906, .926, .084, .096, 4, pane, .5)
    M.box(0, 0, .930, .936, .112, .112, light, .008, light)
    M.join(slate, rect(0, 0, .936, .104, .104), rect(0, 0, .982, .012, .012))
    M.turned(0, 0, 6, [(.978, .010, GOLD), (.986, .012, GOLD), (.990, .005, GOLD), (1, 0)])
    return M


def brandenburg_gate():
    M = Mesh()
    M.depth = .55
    wall, light, shade, green, pale = 'd9c08f', 'f0dfb8', 'a98d60', '5f9a86', '86bda6'
    M.box(0, 0, 0, .03, 3.15, .78, 'b7a688', 0, 'cfc0a2')
    xs = [-1.05, -.66, -.24, .24, .66, 1.05]
    for x in xs:  # The walls between the ways, with a column at either end.
        M.box(x, 0, .03, .56, .085, .42, wall, 0, light, False)
        for e in S:
            y = e*.265
            M.box(x, y, .03, .05, .155, .15, light, 0, light, False)
            M.turned(x, y, 10, [(.05, .070, light), (.065, .060, light), (.525, .050, light), (.54, .066, light), (.56, .070)])
            for k in range(10):  # The flutes.
                a = k*m.tau/10
                M.beam((x+.056*m.cos(a), y+.056*m.sin(a), .07), (x+.047*m.cos(a), y+.047*m.sin(a), .52), .010, shade)
    for z, t, w, d, c in [(.56, .595, 2.30, .70, light), (.595, .64, 2.26, .66, wall), (.64, .665, 2.36, .76, light),
                          (.665, .755, 2.02, .56, wall), (.755, .775, 2.08, .62, light), (.775, .80, 1.25, .50, wall)]:
        M.box(0, 0, z, t, w, d, c, 0, (light, 'cdb98f')[z > .7])
    for e in S:
        F = facade(0, 0, 0 if e == 1 else m.pi)
        for i in range(16):
            M.face(shade, *[F(-1.05+i*.14+j*.028, .332, h) for j, h in [(-1, .60), (1, .60), (1, .635), (-1, .635)]])
        M.face(shade, *[F(j*.46, .283, h) for j, h in [(-1, .675), (1, .675), (1, .745), (-1, .745)]])
        M.face(light, *[F(j*.44, .285, h) for j, h in [(-1, .682), (1, .682), (1, .738), (-1, .738)]])
        # The low wings on the two sides.
        x = e*1.37
        M.box(x, 0, .03, .36, .36, .62, wall, 0, light, False)
        M.box(x, 0, .36, .39, .42, .70, light, 0, light)
        M.join(wall, rect(x, 0, .39, .42, .70), [(x-.002, -.35, .47), (x+.002, -.35, .47), (x+.002, .35, .47), (x-.002, .35, .47)])
        for u in (-.15, -.05, .05, .15):
            for s in S:
                M.turned(x+u, s*.325, 6, [(.03, .026, light), (.36, .022)])
    start = len(M.faces)
    # The chariot with its four horses goes into the city: towards the east, that is the front here.
    M.box(0, -.04, .80, .825, .62, .40, shade, 0, light, False)
    for i, u in enumerate((-.21, -.07, .07, .21)):
        c = (green, pale)[i % 2]
        M.beam((u, -.03, .895), (u, .12, .905), .062, c, .056, True)
        M.beam((u, .11, .905), (u*1.06, .175, .965), .042, c, .030, True)
        M.beam((u*1.06, .165, .965), (u*1.08, .220, .940), .032, c, .020, True)
        for v, f in ((-.02, -.03), (.10, .16)):
            for e in S:
                M.beam((u+e*.018, v, .88), (u+e*.018, f, .822), .016, c)
    M.box(0, -.12, .86, .90, .20, .12, green, .02, pale)
    for e in S:
        ring = lambda x: [(x, -.12+.045*m.cos(k*m.tau/10), .868+.045*m.sin(k*m.tau/10)) for k in range(10)]
        M.join(green, ring(e*.115), ring(e*.130))
        M.face(pale, *ring(e*.130))
    loft(M, 0, -.12, [(.89, .075, .065), (.93, .055, .05), (.955, .065, .045), (.963, .02, .02)], pale)
    ball(M, 0, -.12, .974, .016, 6, pale)
    for e in S:
        M.face(pale, (e*.02, -.135, .955), (e*.13, -.165, .985), (e*.10, -.155, .925), (e*.02, -.135, .915))
    M.beam((.04, -.10, .945), (.085, -.06, .93), .016, pale, caps=True)
    M.beam((.085, -.06, .84), (.085, -.06, .985), .010, green)
    M.turned(.085, -.06, 8, [(.967, .004, GOLD), (.975, .020, GOLD), (.99, .020, GOLD), (1, 0)])
    big = lambda p: (p[0]*1.75, -.04+(p[1]+.04)*1.75, .80+(p[2]-.80)*1.75)
    M.faces[start:] = [tuple(big(p) for p in f) for f in M.faces[start:]]
    return M


def temple_of_heaven():
    M = Mesh()
    M.depth = .68
    marble, cream, red, blue, sky, teal = 'cfc3ab', 'eee5d0', 'a8372a', '2f5488', '4a74ab', '2f7f78'
    n = 24
    for k, r in enumerate((1.06, .90, .75)):  # Three terraces with their rails.
        z = k*.065
        M.turned(0, 0, n, [(z, r, marble), (z+.012, r+.012, cream), (z+.05, r, cream), (z+.065, r+.012, 'd9cdb4'), (z+.067, 0)])
        for i in range(n*2):
            a = (i+.5)*m.pi/n
            if abs(m.cos(a)) < .17/r:
                continue
            M.beam((r*m.cos(a)*.985, r*m.sin(a)*.985, z+.06), (r*m.cos(a)*.985, r*m.sin(a)*.985, z+.112), .020, cream)
        M.turned(0, 0, n, [(z+.088, r*.985, cream), (z+.100, r*.985)])
    for e in S:  # The steps, north and south, with the carved slab in the middle.
        for k in range(3):
            r, z = (1.06, .90, .75)[k], k*.065
            for i in range(4):
                M.box(0, e*(r+.075-i*.022), z, z+.0165*(i+1), .30, .09, marble if i % 2 else 'cfc3ab', 0, cream, False)
            M.face('b9ad97', (-.045, e*(r+.123), z+.004), (.045, e*(r+.123), z+.004), (.045, e*(r+.030), z+.070), (-.045, e*(r+.030), z+.070))
    z0 = .195
    def storey(z, t, r, k):
        M.turned(0, 0, n, [(z, r, red), (t-.040, r, teal), (t-.022, r+.006, GOLD), (t-.016, r+.01, teal), (t, r+.03)])
        for i in range(n):
            F = facade(0, 0, i*m.tau/n)
            v = r*m.cos(m.pi/n)+.002
            u = r*m.sin(m.pi/n)
            if k:
                M.face('c9893a', *[F(j*u*.62, v, h) for j, h in [(-1, z+.022), (1, z+.022), (1, t-.055), (-1, t-.055)]])
                M.face('6b2119', *[F(j*u*.46, v+.002, h) for j, h in [(-1, z+.030), (1, z+.030), (1, t-.063), (-1, t-.063)]])
            else:
                M.face(GOLD, *[F(j*u*.40, v+.004, h) for j, h in [(-1, t-.034), (1, t-.034), (1, t-.026), (-1, t-.026)]])
    def roof(z, r, t, q):
        """Tiles in ribs, hollow as they climb."""
        rows = [(z-.016, r), (z+.004, r+.006)]+[(z+(t-z)*(1-(1-i/4)**1.0)*(i/4)**.35 if i else z+.006, r+(q-r)*i/4) for i in range(1, 5)]
        ring = lambda h, k: [(k*m.cos(i*m.tau/48), k*m.sin(i*m.tau/48), h) for i in range(48)]
        M.join(GOLD, ring(*rows[0]), ring(*rows[1]))
        for a, b in zip(rows[1:], rows[2:]):
            c, d = ring(*a), ring(*b)
            for i in range(48):
                M.face((blue, sky)[i % 2], c[i-1], c[i], d[i], d[i-1])
    storey(z0, .450, .47, 1)
    roof(.450, .555, .520, .36)
    storey(.490, .670, .335, 0)
    roof(.670, .425, .735, .26)
    storey(.705, .855, .235, 0)
    roof(.855, .325, .955, .040)
    M.turned(0, 0, 10, [(.945, .045, GOLD), (.955, .056, GOLD), (.962, .032, BRONZE), (.967, .042, GOLD), (.985, .042, GOLD), (1, 0)])
    return M


ALL = [statue_of_liberty, colosseum, giza_pyramids, arc_de_triomphe, st_basil, big_ben, brandenburg_gate, temple_of_heaven]

if __name__ == '__main__':
    OUT.mkdir(parents=True, exist_ok=True)
    for build in ALL:
        settle(build()).save(build.__name__)
