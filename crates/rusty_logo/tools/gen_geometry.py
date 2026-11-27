import re, math
R='M22 65V31h30c11 0 19 7 19 17 0 6-3 11-8 14l10 3v12l-21-8H38v-4h14c7 0 11-4 11-10s-4-10-11-10H34v20H22Z'
EYE='M34 51h17c2 0 4-2 4-4s-2-4-4-4H34v8Z'
def flatten(d, seg=10):
    toks=re.findall(r'[A-Za-z]|-?\d*\.?\d+', d)
    pts=[]; i=0; cx=cy=0; cmd=None; lastc2=None
    def num():
        nonlocal i; v=float(toks[i]); i+=1; return v
    def cubic(p0,p1,p2,p3):
        for k in range(1,seg+1):
            t=k/seg; u=1-t
            pts.append((u**3*p0[0]+3*u*u*t*p1[0]+3*u*t*t*p2[0]+t**3*p3[0], u**3*p0[1]+3*u*u*t*p1[1]+3*u*t*t*p2[1]+t**3*p3[1]))
    while i<len(toks):
        if re.match('[A-Za-z]',toks[i]): cmd=toks[i]; i+=1
        if cmd in 'Zz': break
        rel=cmd.islower(); c=cmd.upper()
        if c=='M': x,y=num(),num(); cx,cy=(cx+x,cy+y) if rel else (x,y); pts.append((cx,cy)); cmd='l' if rel else 'L'; lastc2=None
        elif c=='L': x,y=num(),num(); cx,cy=(cx+x,cy+y) if rel else (x,y); pts.append((cx,cy)); lastc2=None
        elif c=='H': x=num(); cx=cx+x if rel else x; pts.append((cx,cy)); lastc2=None
        elif c=='V': y=num(); cy=cy+y if rel else y; pts.append((cx,cy)); lastc2=None
        elif c=='C':
            a=[num() for _ in range(6)]
            if rel: a=[a[0]+cx,a[1]+cy,a[2]+cx,a[3]+cy,a[4]+cx,a[5]+cy]
            cubic((cx,cy),(a[0],a[1]),(a[2],a[3]),(a[4],a[5])); lastc2=(a[2],a[3]); cx,cy=a[4],a[5]
        elif c=='S':
            a=[num() for _ in range(4)]
            if rel: a=[a[0]+cx,a[1]+cy,a[2]+cx,a[3]+cy]
            c1=(2*cx-lastc2[0],2*cy-lastc2[1]) if lastc2 else (cx,cy)
            cubic((cx,cy),c1,(a[0],a[1]),(a[2],a[3])); lastc2=(a[0],a[1]); cx,cy=a[2],a[3]
    # dedupe consecutive / closing
    out=[]
    for p in pts:
        if not out or math.dist(out[-1],p)>1e-6: out.append(p)
    if math.dist(out[0],out[-1])<1e-6: out.pop()
    return out
def area(p): return sum(p[i][0]*p[(i+1)%len(p)][1]-p[(i+1)%len(p)][0]*p[i][1] for i in range(len(p)))/2
def earclip(poly):
    idx=list(range(len(poly))); ccw=area(poly)>0; tris=[]
    def cross(o,a,b): return (a[0]-o[0])*(b[1]-o[1])-(a[1]-o[1])*(b[0]-o[0])
    def inside(p,a,b,c):
        d1,d2,d3=cross(a,b,p),cross(b,c,p),cross(c,a,p)
        return not ((d1<0 or d2<0 or d3<0) and (d1>0 or d2>0 or d3>0))
    guard=0
    while len(idx)>3 and guard<10000:
        guard+=1; found=False
        for k in range(len(idx)):
            i0,i1,i2=idx[k-1],idx[k],idx[(k+1)%len(idx)]
            a,b,c=poly[i0],poly[i1],poly[i2]
            cr=cross(a,b,c)
            if (cr>1e-9) if ccw else (cr<-1e-9):
                if not any(inside(poly[j],a,b,c) for j in idx if j not in (i0,i1,i2)):
                    tris.append((i0,i1,i2)); idx.pop(k); found=True; break
        if not found:
            # drop degenerate collinear vertex
            for k in range(len(idx)):
                i0,i1,i2=idx[k-1],idx[k],idx[(k+1)%len(idx)]
                if abs(cross(poly[i0],poly[i1],poly[i2]))<=1e-9: idx.pop(k); found=True; break
        if not found: raise SystemExit('earclip failed')
    tris.append(tuple(idx)); return tris
r=flatten(R,12); e=flatten(EYE,8)
t=earclip(r)
print('R pts',len(r),'tris',len(t),'area',area(r),'tri area sum',sum(abs(area([r[a],r[b],r[c]])) for a,b,c in t))
f=lambda pts: ',\n    '.join(f'[{x:.3f}, {y:.3f}]' for x,y in pts)
rs=f'''//! Géométrie du logo Rusty Suite, en unités du carré de 96 x 96.
//! Fichier généré par tools/gen_geometry.py depuis les tracés SVG officiels : ne pas modifier à la main.

/// Contour du R (polygone simple, ordre du tracé SVG).
pub const R_OUTLINE: [[f32; 2]; {len(r)}] = [
    {f(r)}
];

/// Triangulation du R (indices dans `R_OUTLINE`).
pub const R_TRIANGLES: [[u16; 3]; {len(t)}] = [
    {', '.join(f'[{a}, {b}, {c}]' for a,b,c in t)}
];

/// Contour de la partie blanche du R (l'œil), polygone convexe.
pub const EYE_OUTLINE: [[f32; 2]; {len(e)}] = [
    {f(e)}
];

/// Centre vertical de l'œil (axe du clignement).
pub const EYE_CENTER: [f32; 2] = [44.5, 47.0];
/// Rayon de la pupille.
pub const PUPIL_RADIUS: f32 = 3.2;
/// Point de statut au repos (position du point dans le logo officiel).
pub const DOT_CENTER: [f32; 2] = [73.0, 23.0];
pub const DOT_RADIUS: f32 = 7.0;
/// Fond du logo : carré arrondi.
pub const BG_SIZE: f32 = 96.0;
pub const BG_RADIUS: f32 = 18.0;
/// Rayon de l'orbite du point (animations A, F, G), autour du centre (48, 48).
pub const ORBIT_CENTER: [f32; 2] = [48.0, 48.0];
pub const ORBIT_RADIUS: f32 = 39.0;
pub const ORBIT_DOT_RADIUS: f32 = 6.0;
'''
open('../src/geometry.rs','w').write(rs)
# SVG parts
A='../assets/'
svg=lambda body,vb='0 0 96 96': f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{vb}">{body}</svg>\n'
parts={
 'logo-official.svg': f'<rect width="96" height="96" rx="18" fill="#111827"/><path d="{R}" fill="#f97316"/><path d="{EYE}" fill="#f8fafc"/><circle cx="73" cy="23" r="7" fill="#14b8a6"/>',
 'logo-app.svg': f'<rect width="96" height="96" rx="18" fill="#111827"/><path d="{R}" fill="#f97316"/><path d="{EYE}" fill="#f8fafc"/><circle cx="73" cy="23" r="7" fill="#f8fafc"/>',
 'part-background.svg': '<rect width="96" height="96" rx="18" fill="#111827"/>',
 'part-r.svg': f'<path d="{R}" fill="#f97316"/>',
 'part-eye.svg': f'<path d="{EYE}" fill="#f8fafc"/>',
 'part-r-with-eye.svg': f'<path d="{R}" fill="#f97316"/><path d="{EYE}" fill="#f8fafc"/>',
}
for k,v in parts.items(): open(A+k,'w').write(svg(v))
small={'part-pupil.svg':('#111827',3.2),'dot-idle.svg':('#f8fafc',7),'dot-working.svg':('#eab308',7),'dot-success.svg':('#22c55e',7),'dot-error.svg':('#ef4444',7)}
for k,(c,rr) in small.items(): open(A+k,'w').write(svg(f'<circle cx="{rr}" cy="{rr}" r="{rr}" fill="{c}"/>',f'0 0 {2*rr} {2*rr}'))
print(sorted(parts)+sorted(small))
