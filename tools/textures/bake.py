# python3 bake.py OUT, from a folder with the 1K-JPG packs of ambientCG unpacked as Paper001/,
# Paper003/ and Paper006/ (https://ambientcg.com/get?file=Paper001_1K-JPG.zip).
# Bakes assets/textures/*.png: grey 128 = the paper's own colour, darker and lighter around it.
import numpy as np, sys
from PIL import Image, ImageFilter
out=sys.argv[1]; N=512
def load(n): return Image.open(f'{n}/{n}_1K-JPG_Color.jpg').convert('L')
def tile(im):
    # offset-blend so the edges meet
    a=np.asarray(im).astype(float); h,w=a.shape; m=64
    a=a[:N+m,:N+m]
    r=np.linspace(0,1,m); r=r*r*(3-2*r)
    x=a[:,:N].copy(); x[:,:m]=a[:,:m]*r+a[:,N:N+m]*(1-r)
    y=x[:N].copy(); y[:m]=x[:m]*r[:,None]+x[N:N+m]*(1-r)[:,None]
    return y
def norm(a,s): a=(a-a.mean())/a.std(); return np.clip(a,-4,4)*s
def high(a,k):
    # Without what is wider than k pixels, or the repetition shows.
    f=np.fft.fftfreq(N); g=np.exp(-2*(np.pi*k)**2*(f[:,None]**2+f[None]**2))
    return a-np.fft.ifft2(np.fft.fft2(a)*g).real
def low(a,k): return a-high(a,k)
def even(a,k):
    # The same strength everywhere: a darker patch would give the repetition away.
    return a/np.sqrt(low(a*a,k).clip(a.var()*.05))
grain=norm(even(high(tile(load('Paper001')),10),20),1)
folds=norm(high(tile(load('Paper003').resize((640,640))),60),1)
fibre=norm(even(high(tile(load('Paper006')),10),20),1)
def save(a,n):
    g=np.clip(128+a,0,255).round().astype('uint8'); Image.fromarray(g).save(f'{out}/{n}.png',optimize=True)
    t=np.tile(g,(2,2)); print(n,g.std(), 'seam',abs(g[:,0].astype(int)-g[:,-1]).mean(),'inside',abs(g[:,100].astype(int)-g[:,101]).mean())
save(grain*8+folds*1.5,'paper'); save(fibre*10+folds*1.5,'card')
