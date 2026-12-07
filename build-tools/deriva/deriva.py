"""Vista previa de la deriva continental de Pangea (mismo modelo que src/planet/deriva.rs).
Uso: python3 -I build-tools/deriva/deriva.py src/planet/deriva.json salida/ [fechas...]"""
import json, math, sys
import numpy as np
from PIL import Image

def vec(lat, lon):
    la, lo = math.radians(lat), math.radians(lon)
    return np.array([math.cos(la)*math.cos(lo), math.cos(la)*math.sin(lo), math.sin(la)])

def latlon(v):
    return math.degrees(math.asin(max(-1, min(1, v[2])))), math.degrees(math.atan2(v[1], v[0]))

def qmul(a, b):
    w1,x1,y1,z1 = a; w2,x2,y2,z2 = b
    return np.array([w1*w2-x1*x2-y1*y2-z1*z2, w1*x2+x1*w2+y1*z2-z1*y2, w1*y2-x1*z2+y1*w2+z1*x2, w1*z2+x1*y2-y1*x2+z1*w2])

def qaxis(axis, ang):
    n = np.linalg.norm(axis)
    if n < 1e-12: return np.array([1.0,0,0,0])
    axis = axis/n
    return np.concatenate([[math.cos(ang/2)], axis*math.sin(ang/2)])

def qconj(q): return np.array([q[0],-q[1],-q[2],-q[3]])

def qrot(q, v):
    return qmul(qmul(q, np.concatenate([[0], v])), qconj(q))[1:]

def qmove(a, b):
    ang = math.acos(max(-1, min(1, float(np.dot(a, b)))))
    ax = np.cross(a, b)
    if np.linalg.norm(ax) < 1e-9:
        return np.array([1.0,0,0,0]) if ang < 1 else qaxis(np.array([0,0,1.0]) if abs(a[2])<0.9 else np.array([1.0,0,0]), math.pi)
    return qaxis(ax, ang)

def slerp(a, b, t):
    d = float(np.dot(a, b))
    if d < 0: b, d = -b, -d
    if d > 0.9995:
        r = a + t*(b-a); return r/np.linalg.norm(r)
    th = math.acos(d)
    return (math.sin((1-t)*th)*a + math.sin(t*th)*b)/math.sin(th)

def centro(bloque):
    s = sum(vec(lat, lon) for lon, lat in bloque["contornos"][0])
    return s/np.linalg.norm(s)

def claves(bloque):
    c0 = centro(bloque)
    ks = [(0.0, np.array([1.0,0,0,0]))]
    for k in bloque["claves"]:
        t = vec(k["lat"], k["lon"])
        q = qmul(qaxis(t, math.radians(k.get("giro", 0))), qmove(c0, t))
        ks.append((float(k["ma"]), q))
    ks.sort(key=lambda x: x[0])
    return ks

def rot_bloque(datos, b, ma):
    """Rotación de un bloque en la fecha `ma`: sus claves, y antes de la base de su grupo, la
    rotación del grupo (interpolada) aplicada sobre la posición del bloque en la base."""
    for g in datos.get("grupos", []):
        if b["id"] in g["miembros"] and ma < g["base"]:
            gk = [(float(g["base"]), np.array([1.0,0,0,0]))]
            for k in g["claves"]:
                gk.append((float(k["ma"]), qaxis(vec(*k["polo"]), math.radians(k["angulo"]))))
            gk.sort(key=lambda x: x[0])
            return qmul(rot(gk, ma), rot(claves(b), float(g["base"])))
    return rot(claves(b), ma)

def rot(ks, ma):
    if ma <= ks[0][0]: return ks[0][1]
    if ma >= ks[-1][0]: return ks[-1][1]
    for (m0, q0), (m1, q1) in zip(ks, ks[1:]):
        if m0 <= ma <= m1:
            return slerp(q0, q1, (ma-m0)/(m1-m0))

def pip(lon, lat, poly):
    dentro = False
    n = len(poly)
    for i in range(n):
        x1, y1 = poly[i]; x2, y2 = poly[(i+1) % n]
        if (y1 > lat) != (y2 > lat):
            x = x1 + (lat-y1)*(x2-x1)/(y2-y1)
            if lon < x: dentro = not dentro
    return dentro

W, H = 128, 64
def cubiertas(datos, ma):
    """Por casilla, cuántos bloques la cubren."""
    rots = [qconj(rot_bloque(datos, b, ma)) for b in datos["bloques"]]
    n = np.zeros((H, W), int)
    for y in range(H):
        lat = math.degrees(math.asin((2*(H-1-y)+1)/H - 1))  # igual que el juego, con el norte arriba
        for x in range(W):
            lon = -180 + (x+0.5)*360/W
            v = vec(lat, lon)
            for b, qi in zip(datos["bloques"], rots):
                la0, lo0 = latlon(qrot(qi, v))
                if any(pip(lo0, la0, c) for c in b["contornos"]):
                    n[y, x] += 1
    return n

def pintar(n, ruta):
    col = np.array([[30,60,140],[200,160,90],[120,70,40],[90,40,20]], np.uint8)
    img = col[np.minimum(n, 3)]
    Image.fromarray(img).resize((W*4, H*4), Image.NEAREST).save(ruta)

if __name__ == "__main__":
    datos = json.load(open(sys.argv[1]))
    for b in datos["bloques"]:
        print(b["id"], "centro actual (lat, lon) = %.1f, %.1f" % latlon(centro(b)))
    for f in sys.argv[3:]:
        ma = float(f)
        pintar(cubiertas(datos, ma), "%s/%+04d.png" % (sys.argv[2], int(ma)))
