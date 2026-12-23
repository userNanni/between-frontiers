"""The landmarks of the map up close, drawn by code: writes `assets/map/models/*.mesh`.

    python3 tools/models/landmarks.py [folder]

One unit is the height of the model, south is +y and the base sits on z = 0. The map does not
shorten the ground, only leans what is tall, so towers are flattened along y (`depth`) to look
square. `*.mesh`, little-endian: "BFM1", u32 triangles, then 22 bytes each: nine i16 (the corners,
4096 to the unit), sRGB and a zero byte.
"""
from pathlib import Path
import math as m
import struct
import sys
import numpy as np

OUT = Path(sys.argv[1] if len(sys.argv) > 1 else 'assets/map/models')
S = (-1, 1)
CORNERS = [(i, j) for i in S for j in S]
LAYOUT = np.dtype([('p', '<i2', (3, 3)), ('c', 'u1', 4)])
GOLD, BRONZE = 'e6ac46', 'ad672a'
STONE, CREAM, SAND = 'd8bd94', 'f9e8c3', 'af8865'
GLASS = '374758'


def rect(x, y, z, w, d, ch=0):
    a, b = w/2, d/2
    if not ch:
        return [(x+i*a, y+j*b, z) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    return [(x+u,y+v,z) for u,v in [(-a+ch,-b),(a-ch,-b),(a,-b+ch),
        (a,b-ch),(a-ch,b),(-a+ch,b),(-a,b-ch),(-a,-b+ch)]]


def facade(x, y, ang):
    """Coordinates of one side of a building: along it, out of it, up."""
    c,s = m.cos(ang),m.sin(ang)
    return lambda u,v,h:(x+u*c-v*s, y+u*s+v*c, h)


def ogive(r, base, h):
    return [(r*u,base+h*z) for u,z in
            [(-1,0),(-1,.58),(-.90,.73),(-.60,.86),(0,1),
             (.60,.86),(.90,.73),(1,.58),(1,0)]]


class Mesh:
    def __init__(self):
        self.faces = []
        self.colours = []
        self.depth = 1.

    def face(self, colour, *p):
        for j in range(1,len(p)-1):
            self.faces.append((p[0],p[j],p[j+1]))
            self.colours.append(bytes.fromhex(colour))

    def join(self, colour, a, b, closed=True):
        for i in range(0 if closed else 1,len(a)):
            self.face(colour,a[i-1],a[i],b[i],b[i-1])

    def box(self,x,y,z,t,w,d,colour,ch=0,top=None,base=True):
        a,b = [rect(x,y,h,w,d,ch) for h in (z,t)]
        self.join(colour,a,b)
        self.face(top or colour,*b)
        if z>0 and base:
            self.face(colour,*a)

    def collar(self,z,t,r,hole,colour,top):
        a,b,c,d = [rect(0,0,h,2*k,2*k) for h,k in
                   ((z,r),(t,r),(t,hole),(z,hole))]
        self.join(colour,a,b)
        self.join(top,b,c)
        self.join(colour,c,d)
        self.join(colour,d,a)

    def turned(self,x,y,n,profile):
        """A profile of (height, radius, colour up to the next section)."""
        circle = [(m.cos((i+.5)*m.tau/n),m.sin((i+.5)*m.tau/n)) for i in range(n)]
        for j,(z,r,*material) in enumerate(profile):
            now = [(x+c*r,y+s*r,z) for c,s in circle]
            if j:
                self.join(colour,before,now)
            before = now
            if material:
                colour = material[0]

    def beam(self,p,q,w,colour,w2=None,caps=False):
        # Square section across the axis; joints and crossbars hide the ends.
        d = np.subtract(q,p,dtype=float)
        d /= np.linalg.norm(d)
        a = np.cross(d,[0,0,1] if abs(d[2])<.98 else [0,1,0])
        a /= np.linalg.norm(a)
        b = np.cross(d,a)
        k = np.array([a+b,a-b,-a-b,b-a])*.5
        lo,hi = p+w*k,q+(w2 or w)*k
        self.join(colour,lo,hi)
        if caps:
            self.face(colour,*lo)
            self.face(colour,*hi)

    def niche(self,F,u,v,z,w,h,colour,rim=None,inner=None):
        """A pointed niche with its frame and the shade within."""
        def line(r,b,t,d):
            return [F(u+i,v+d,k) for i,k in ogive(r,b,t)]
        a = line(w*.50,z,h,0)
        if rim:
            b = line(w*.424,z,h-.08*w,.001)
            self.join(rim,a,b,False)
            a = b
        if inner:
            b = line(w*.357,z,h-.17*w,.002)
            self.join(inner,a,b,False)
            a = b
        self.face(colour,*a)

    def dome(self,x,y,z,r,h,n,colour,edge):
        self.turned(x,y,n,[(z+h*t,r*k,c) for t,k,c in
            [(0,.79,edge),(.10,.89,colour),(.28,1,colour),(.47,.975,colour),
             (.65,.82,colour),(.79,.56,colour),(.92,.22,edge),(1,0,edge)]])

    def save(self,name):
        p = np.array(self.faces)
        p[...,1] *= self.depth
        assert abs(p[...,2].min()) < 1e-9
        centre = (p[...,:2].max((0,1))+p[...,:2].min((0,1)))/2
        assert np.max(abs(centre))<1e-7,centre
        p = np.rint(p*(4096/p[...,2].max())).astype('i4')
        assert np.max(abs(p))<32768
        ok = np.any(np.cross(p[:,1]-p[:,0],p[:,2]-p[:,0]),axis=1)
        a = np.zeros(len(p),dtype=LAYOUT)
        a['p'] = p
        a['c'][:,:3] = np.frombuffer(b''.join(self.colours),'u1').reshape(-1,3)
        a = a[ok]
        assert len(a)<=6000,(name,len(a))
        (OUT/(name+'.mesh')).write_bytes(struct.pack('<4sI',b'BFM1',len(a))+a.tobytes())
        print(name,len(a))
        return len(a)


def lattice(M, levels, crossed=True):
    """Posts with braces and belts between square sections; each level is height, half width,
    thickness, colour and thickness of the brace."""
    for k,((z,r,w,c,d),(t,R,W,*_)) in enumerate(zip(levels,levels[1:])):
        for i,j in CORNERS:
            M.join(c,rect(i*r,j*r,z,w,w),rect(i*R,j*R,t,W,W))
        for l in range(4):
            F = facade(0,0,l*m.pi/2)
            if d:
                for e in (S if crossed else [(-1)**(l+k)]):
                    M.beam(F(e*r,r,z),F(-e*R,R,t),d,c,d*.86)
                M.beam(F(-r,r,z),F(r,r,z),d*.9,c)


def eiffel_tower():
    M = Mesh()
    M.depth = .72
    iron,honey,shade,eave = '80452b','a96841','573029','d69b59'
    # Each leg is a lattice of its own, bent inwards.
    leg = [(.019,.163,.068),(.091,.130,.053),(.187,.096,.044),
             (.274,.070,.036),(.379,.045,.026)]
    for i,j in CORNERS:
        M.box(i*.163,j*.163,0,.014,.082,.082,SAND,.009,STONE)
        M.box(i*.163,j*.163,.014,.026,.073,.073,shade,0,honey,False)
        for k,((z,r,w),(t,R,W)) in enumerate(zip(leg,leg[1:])):
            a,b = rect(i*r,j*r,z,w-.012,w-.012),rect(i*R,j*R,t,W-.012,W-.012)
            for l in range(4):
                h = .015-k*.0017
                M.join(iron,rect(*a[l],h,h),rect(*b[l],h-.0017,h-.0017))
                M.beam(a[l],a[l-1],.009,iron)
                M.beam(a[l],b[l-1],.009-k*.001,honey)
                M.beam(a[l-1],b[l],.009-k*.001,honey)
    for l in range(4):
        F = facade(0,0,l*m.pi/2)
        # The arch stands back from the cornice.
        def point(x,z):
            return F(x,.188-.395*z,z)
        curve = [point(.126*m.sin(i*m.pi/14),.036+.141*m.cos(i*m.pi/14)) for i in range(-6,7)]
        for a,b in zip(curve,curve[1:]):
            M.beam(a,b,.016,iron,caps=True)
        for e in S:
            M.beam(curve[6+e*3],point(e*.081,.19),.008,honey)
            M.beam(F(e*.074,.087,.203),F(0,.063,.288),.009,iron)
            M.beam(F(e*.048,.045,.37),F(0,.063,.288),.009,iron)
            M.beam(F(e*.082,.087,.203),F(e*.041,.045,.37),.011,honey)
        M.beam(F(-.071,.062,.288),F(.071,.062,.288),.008,honey)
    for z,r,f in [(.18,.125,.083),(.365,.069,.034)]:
        M.collar(z,z+.009,r,f,shade,honey)
        M.collar(z+.009,z+.022,r-.003,f,iron,honey)
        M.collar(z+.022,z+.027,r+.001,f,eave,honey)
        M.collar(z+.027,z+.034,r,r-.005,iron,eave)
        M.collar(z+.027,z+.029,r-.012,f+.002,shade,iron)
    lattice(M,[(.39,.043,.015,iron,.009),(.478,.032,.013,iron,.008),
                 (.562,.025,.012,iron,.007),(.644,.019,.011,iron,.006),
                 (.716,.015,.010,iron,.006),(.782,.013,.010,iron,.005),
                 (.857,.011,.009)])
    M.turned(0,0,8,[(.842,.018,iron),(.857,.028,shade),(.866,.028,eave),
                   (.87,.029,GLASS),(.889,.026,eave),(.895,.030,iron),
                   (.907,.021,honey),(.914,.011,iron),(.954,.009,honey),(.956,.006,iron),(.986,.005,GOLD),(1,0)])
    return M


def tokyo_tower():
    M = Mesh()
    M.depth = .71
    scarlet,orange,milk = 'ba311c','eb4f1c','fff5df'
    for i,j in CORNERS:
        M.box(i*.153,j*.153,0,.024,.064,.064,SAND,.009,CREAM)
        M.box(i*.153,j*.153,.024,.038,.05,.05,scarlet,base=False)
    lattice(M,[(.025,.153,.035,scarlet,0),(.133,.109,.026,orange,.015),
                 (.232,.077,.023,scarlet,.013),(.309,.061,.020,milk,.013),
                 (.432,.042,.016,scarlet,0),(.491,.036,.015,orange,.009),
                 (.563,.028,.013,milk,.008),(.632,.023,.011,scarlet,.007),
                 (.695,.018,.011,milk,.007),(.750,.014,.009)])
    for l in range(4):
        F = facade(0,0,l*m.pi/2)
        for e in S:
            M.beam(F(e*.152,.153,.027),F(e*.056,.109,.132),.016,orange)
        M.beam(F(-.118,.112,.129),F(.118,.112,.129),.018,scarlet,caps=True)
    M.collar(.222,.237,.091,.057,milk,milk)
    M.collar(.301,.319,.075,.037,milk,milk)
    # The square observatory with cut corners and two storeys of glass.
    for b,t,r,c in [(.400,.422,.067,scarlet),(.422,.431,.078,milk),
                    (.431,.459,.074,GLASS),(.459,.466,.075,milk),
                    (.466,.484,.074,GLASS),(.484,.495,.079,milk)]:
        M.box(0,0,b,t,r*2,r*2,c,.024,base=b not in (.431,.466))
    for l in range(4):
        F = facade(0,0,l*m.pi/2)
        for a in (-.048,-.016,.016,.048):
            M.beam(F(a,.074,.431),F(a,.074,.484),.004,'7f9ca5')
    M.box(0,0,.495,.504,.104,.104,scarlet,.012,orange,False)
    M.collar(.503,.514,.047,.038,orange,orange)
    M.turned(0,0,10,[(.72,.022,milk),(.733,.038,GLASS),(.752,.038,milk),
                     (.762,.034,scarlet),(.775,.019,orange),(.822,.018,milk),
                     (.866,.014,scarlet),(.91,.012,milk),(.95,.010,scarlet),
                     (.991,.007,orange),(1,0)])
    return M


def taj_mahal():
    M = Mesh()
    snow,bone,ivory,stone = 'fff9ed','cbb59f','f4e3cb','bc9875'
    shade,window,inlay = '876359','473a43','b37647'
    # Terrace, sandstone courses and paving.
    M.box(0,0,0,.029,1.244,1.028,'b76946',.045,'d79c68')
    M.box(0,0,.029,.068,1.198,.980,stone,.04)
    M.box(0,0,.068,.082,1.226,1.008,snow,.043,bone)
    M.box(0,0,.082,.085,1.145,.927,inlay,.03,base=False)
    M.box(0,0,.085,.089,1.124,.906,ivory,.03,base=False)
    M.box(0,0,.089,.107,.79,.743,bone,.138,snow,False)
    M.box(0,0,.107,.387,.724,.66,ivory,.105,base=False)
    M.box(0,0,.38,.397,.744,.68,stone,.115,bone)
    M.box(0,0,.397,.412,.76,.696,snow,.12,snow)
    M.box(0,0,.412,.414,.707,.643,bone,.11,base=False)
    M.box(0,0,.414,.416,.674,.61,ivory,.107,base=False)
    # Marble steps before the south gate.
    for k in range(3):
        M.box(0,.421-k*.019,.089,.095+.006*k,.218,.052,stone,0,ivory,False)
    for l in range(4):
        F = facade(0,0,l*m.pi/2)
        v = (.33,.362)[l%2]
        # The iwan stands out, dark within, with a smaller arch and a gilt frame.
        u = v+.054
        M.face(ivory,F(-.147,v,.456),F(.147,v,.456),F(.147,u,.456),F(-.147,u,.456))
        M.face(bone,F(-.147,v,.405),F(.147,v,.405),F(.147,v,.456),F(-.147,v,.456))
        for e in S:
            M.face(ivory,F(e*.147,v,.109),F(e*.147,u,.109),F(e*.147,u,.456),F(e*.147,v,.456))
            x = e*(.202 if l%2==0 else .187)
            for z in (.118,.251):
                M.niche(F,x,v+.001,z,.084,.116,shade,stone)
                M.niche(F,x,v+.004,z,.043,.077,window)
            M.turned(*F(e*.142,u,.0)[:2],6,[(.11,.010,snow),(.45,.010,stone),
                    (.464,.015,GOLD),(.491,0)])
        a = [F(x,u,z) for x,z in ogive(.122,.107,.319)]
        b = [F(x,u+.001,z) for x,z in ogive(.110,.107,.304)]
        c = [F(x,v+.003,z) for x,z in ogive(.093,.107,.279)]
        M.join(ivory,a,[F(m.copysign(.147,x) if x else 0,u,z)
                for x,z in [(-1,.107),(-1,.29),(-1,.39),(-1,.456),
                            (0,.456),(1,.456),(1,.39),(1,.29),(1,.107)]],False)
        M.join(inlay,a,b,False)
        M.join(stone,b,c,False)
        M.face(shade,*c)
        M.niche(F,0,v+.006,.107,.139,.207,window,bone,inlay)
        M.niche(F,0,v+.011,.107,.065,.117,'281f2e',stone)
        M.join(snow,[F(x,u+.002,.441) for x in (-.146,.146)],
               [F(x,u+.002,.456) for x in (-.146,.146)],False)
        # Windows on the four cut corners.
        i,j = CORNERS[l]
        G = facade(i*.3105,j*.2785,m.atan2(-i,j))
        for z in (.118,.251):
            M.niche(G,0,.001,z,.099,.117,shade,stone)
            M.niche(G,0,.004,z,.054,.075,window)
    # The band of the drum and the petals under the dome.
    M.turned(0,0,16,[(.414,.203,stone),(.439,.201,ivory),
                    (.496,.186,GOLD),(.51,.196,stone),(.517,.187)])
    for k in range(16):
        f=facade(0,0,(k+.5)*m.pi/8)
        M.face('dfc19d',f(-.024,.192,.494),f(.024,.192,.494),f(0,.197,.469))
    M.dome(0,0,.51,.213,.396,20,snow,bone)
    M.turned(0,0,10,[(.861,.059,GOLD),(.883,.048,GOLD),(.90,.018,BRONZE),(.914,.018,GOLD),
                    (.928,.028,GOLD),(.944,.013,BRONZE),(1,0)])
    for i,j in CORNERS:
        x,y = i*.224,j*.205
        M.turned(x,y,8,[(.416,.085,stone),(.432,.072,shade),(.495,.066,ivory),
                       (.50,.084,snow),(.51,.083,bone),(.518,.058)])
        for k in range(8):
            a=k*m.pi/4
            xx,yy=x+.065*m.cos(a),y+.065*m.sin(a)
            M.join(snow,rect(xx,yy,.432,.015,.015),rect(xx,yy,.499,.015,.015))
        M.dome(x,y,.51,.066,.083,8,snow,bone)
        M.turned(x,y,6,[(.584,.012,GOLD),(.626,0)])
        x,y = i*.546,j*.432
        M.turned(x,y,8,[(.078,.075,stone),(.115,.074,snow),(.14,.052,ivory),
              (.263,.047,stone),(.276,.059,snow),(.289,.059,bone),(.295,.045,snow),
              (.422,.040,stone),(.432,.053,snow),(.444,.053,bone),(.449,.039,ivory),
              (.557,.036,stone),(.571,.054,snow),(.582,.054,bone),(.59,.033,window),
              (.643,.033,snow),(.65,.047,snow),(.658,.046,bone),(.662,.032)])
        for k in range(4):
            f=facade(x,y,k*m.pi/2)
            M.beam(f(0,.032,.588),f(0,.032,.648),.009,snow)
        M.dome(x,y,.66,.041,.05,8,snow,bone)
        M.turned(x,y,6,[(.702,.009,GOLD),(.74,0)])
    return M


def tower_bridge():
    M = Mesh()
    blue,sky,rim = '347ca4','73c2dc','bbebef'
    slate,slate_light,granite = '405772','526b83','897868'
    pale,limestone = 'efdbb8','caa982'
    # Road, pavements and the joint between the two leaves.
    M.box(0,0,.121,.16,.375,3.48,blue,0,'86715f')
    M.box(0,0,.16,.164,.279,3.48,'ac957e',base=False)
    M.box(0,0,.164,.166,.279,.021,GLASS,base=False)
    for e in S:
        M.box(e*.159,0,.16,.174,.046,3.48,pale)
        M.box(e*.189,0,.153,.19,.016,3.48,blue,0,sky)
        # The high walkways, braced in X.
        x=e*.146
        M.box(x,0,.60,.68,.080,1.16,blue,0,sky)
        M.box(x,0,.676,.691,.093,1.16,rim,0,blue)
        M.box(x,0,.59,.608,.10,1.16,blue,0,sky)
        for a in S:
            M.box(x+a*.04,0,.69,.696,.010,1.16,sky)
        for k in range(8):
            y = -.48+k*.12
            for s in S:
                M.beam((e*.187,y,.64+s*.033),(e*.187,y+.12,.64-s*.033),.012,pale)
    for e in S:
        y=e*.603
        M.box(0,y,0,.099,.627,.368,granite,.108,limestone)
        M.box(0,y,.099,.128,.644,.378,pale,.104)
        M.box(0,y,.128,.157,.554,.303,limestone,.058,pale,False)
        # The open gate, with masonry above the road.
        for i in S:
            M.box(i*.192,y,.15,.70,.136,.221,STONE,.015)
        M.box(0,y,.382,.739,.494,.223,STONE)
        for i in S:
            F = facade(0,y+i*.112,0 if i==1 else m.pi)
            curve = [(-.127,.272),(-.113,.321),(-.079,.357),(0,.382),
                     (.079,.357),(.113,.321),(.127,.272)]
            a = [F(x,0,z) for x,z in curve]
            M.join(STONE,a,[F(x,0,.383) for x,z in curve],False)
            M.join(pale,a,[F(x*1.115,.004,z+.022) for x,z in curve],False)
            if i==1:
                M.join(granite,a,[F(x,-.224,z) for x,z in curve],False)
            for x in (-.104,0,.104):
                M.niche(F,x,.003,.441,.071,.127,GLASS,pale)
                M.niche(F,x,.003,.623,.061,.09,GLASS,pale)
            G = facade(i*.261,y,-i*m.pi/2)
            for z in (.228,.453,.63):
                M.niche(G,0,.001,z,.09,.124,GLASS,pale)
                M.face(pale,G(-.006,.003,z),G(.006,.003,z),G(.006,.003,z+.091),G(-.006,.003,z+.091))
        for z in (.406,.581,.718):
            M.box(0,y,z,z+.023,.521,.25,pale,.011)
        M.box(0,y,.741,.766,.53,.278,granite,.013,pale)
        M.join(slate,rect(0,y,.765,.48,.266),rect(0,y,.969,.196,.014))
        for i in S:
            for j in S:
                M.beam((i*.232,y+j*.13,.766),(i*.094,y,.972),.014,slate_light)
        M.box(0,y,.967,.986,.231,.026,GOLD)
        # Pennants with the cross of Saint George.
        M.turned(0,y,6,[(.982,.009,BRONZE),(1.187,.007,GOLD),(1.205,0)])
        def cloth(a,v):
            return (-.69*a,y+.89*a+.014*m.sin(a*40),1.178+.016*m.sin(36*a)-v)
        for a,b in zip((0,.058,.084,.12),(.058,.084,.12,.177)):
            for c,d in zip((0,.034,.059),(.034,.059,.093)):
                colour='c6382a' if a==.058 or c==.034 else 'fff9ed'
                M.face(colour,cloth(a,c),cloth(b,c),cloth(b,d),cloth(a,d))
        for i,j in CORNERS:
            x,b=i*.217,y+j*.112
            M.turned(x,b,8,[(.171,.068,limestone),(.245,.055,STONE),(.557,.053,pale),
                            (.583,.067,limestone),(.6,.062,pale),(.759,.063,limestone),
                            (.771,.075,pale),(.802,.074,slate),(.817,.078,slate_light),
                            (1.022,.012,GOLD),(1.063,0)])
            for k in range(4):
                F=facade(x,b,k*m.pi/2)
                M.niche(F,0,.059,.64,.026,.078,GLASS)
        # Hangers and cables.
        for i in S:
            x=i*.238
            def cable(t):
                return e*(.736+t*.966),.198+.408*(1-t)**2
            for k in range(9):
                a,h = cable(k/9)
                b,g = cable((k+1)/9)
                if k:
                    M.beam((i*.187,a,.174),(x,a,.174),.019,blue)
                    M.beam((x,a,.166),(x,a,h),.017,sky)
                M.beam((x,a,h-.012),(x,b,g-.012),.058,blue,caps=True)
                M.beam((x,a,h+.009),(x,b,g+.009),.050,sky,caps=True)
                M.beam((x,a,h+.035),(x,b,g+.035),.015,rim)
            M.box(i*.215,e*1.685,.136,.232,.119,.106,blue,.01,sky)
    return M


if __name__ == '__main__':
    OUT.mkdir(parents=True, exist_ok=True)
    for build in (eiffel_tower, taj_mahal, tokyo_tower, tower_bridge):
        build().save(build.__name__)
