"""Rebuild the portrait parts from the project root using Blender -b -P art/portraits.py.

Every tile is one layer of a low-poly head: shirt, head, wrinkles, eyes, brows, mouth,
beard, hair, glasses. The game stacks and tints them (see src/ui/portrait.rs)."""
import bpy as b, math, os, random, sys, tempfile
from math import sin, cos, pi, exp
from mathutils import Vector
import numpy as np

TILE, COLUMNS, ROWS = 192, 8, 6
b.ops.wm.read_factory_settings(use_empty=True)
sc = b.context.scene
sc.render.engine = 'CYCLES'
sc.cycles.samples = 40
sc.cycles.max_bounces = 3
sc.cycles.use_denoising = False
sc.render.film_transparent = True
sc.render.resolution_x = sc.render.resolution_y = TILE
sc.view_settings.view_transform = 'Standard'
sc.world = b.data.worlds.new('Studio')
sc.world.color = (.36, .38, .42)

def mat(name, c, rough=.75, holdout=False):
    m = b.data.materials.new(name)
    m.use_nodes = True
    n = m.node_tree.nodes
    if holdout:
        n.clear()
        out, hold = n.new('ShaderNodeOutputMaterial'), n.new('ShaderNodeHoldout')
        m.node_tree.links.new(hold.outputs[0], out.inputs[0])
        return m
    p = n.get('Principled BSDF')
    p.inputs['Base Color'].default_value = (*c, 1)
    p.inputs['Roughness'].default_value = rough
    return m
pale = mat('Pale', (.82, .82, .82))          # tinted by the game
dark = mat('Dark', (.012, .014, .02), .3)
white = mat('White', (.86, .86, .84), .4)
lips = mat('Lips', (.62, .40, .38))
ink = mat('Ink', (0, 0, 0), 1)
hold = mat('Hold', (0, 0, 0), holdout=True)

for name, place, power, size in [('Key', (-3.2, -5, 4.2), 520, 2.4), ('Fill', (4.5, -4, 1), 150, 4), ('Rim', (2.6, 4, 4), 420, 2)]:
    light = b.data.lights.new(name, 'AREA')
    light.energy, light.size = power, size
    o = b.data.objects.new(name, light)
    o.location = place
    o.rotation_euler = (Vector((0, 0, -.2)) - o.location).to_track_quat('-Z', 'Y').to_euler()
    sc.collection.objects.link(o)
cam = b.data.cameras.new('Camera')
cam.type, cam.ortho_scale = 'ORTHO', 3.12
eye = b.data.objects.new('Camera', cam)
eye.location = (.03, -8, -.06)
eye.rotation_euler = (pi / 2, 0, 0)
sc.collection.objects.link(eye)
sc.camera = eye

TURN = .30  # a slight three-quarter view
layers = {}
def add(layer, verts, faces, m, turn=TURN, smooth=False):
    mesh = b.data.meshes.new(layer)
    c, s = cos(turn), sin(turn)
    mesh.from_pydata([(x * c - y * s, x * s + y * c, z) for x, y, z in verts], [], faces)
    mesh.materials.append(m)
    for p in mesh.polygons:
        p.use_smooth = smooth
    o = b.data.objects.new(layer, mesh)
    sc.collection.objects.link(o)
    layers.setdefault(layer, []).append(o)
    return o
def ico(level):
    b.ops.mesh.primitive_ico_sphere_add(subdivisions=level, radius=1)
    o = b.context.object
    v = [tuple(p.co.normalized()) for p in o.data.vertices]
    f = [tuple(p.vertices) for p in o.data.polygons]
    b.data.objects.remove(o)
    return v, f
SPHERE, BALL, BEAD = ico(4), ico(3), ico(2)

def gauss(x, y, w):
    return exp(-(x * x + y * y) / (w * w))
def face(d, jaw=1):
    """Surface of the head in direction d for a narrow, medium or square jaw."""
    x, y, z = d
    px, py, pz = x * .76, y * .92, z * 1.06
    low = max(0, -z)
    narrow = [.50, .38, .24][jaw]
    px *= 1 - narrow * low ** 1.5
    if y < 0:
        py *= .94
        py -= .13 * low ** 2 * (1 - abs(x))                    # chin
        py -= .05 * gauss(abs(x) - .52, z + .12, .26)           # cheekbones
        py += .10 * gauss(abs(x) - .33, z - .10, .17)           # eye sockets
        py -= .05 * gauss(x * .5, z - .30, .14)                 # brow
    else:
        py *= 1 + .06 * max(0, z)
        px *= 1 - .10 * low
    if z > .5:
        pz *= 1 - .05 * (z - .5)
    return px, py, pz
def ellipsoid(layer, at, size, m, base=BEAD, **kw):
    v, f = base
    return add(layer, [(at[0] + x * size[0], at[1] + y * size[1], at[2] + z * size[2]) for x, y, z in v], f, m, **kw)
def tube(layer, points, r, m, ends=True, **kw):
    """A tapered tube through points, used for brows, lips, folds and frames."""
    verts, faces, n = [], [], 6
    for i, p in enumerate(points):
        a = Vector(points[max(i - 1, 0)]); c = Vector(points[min(i + 1, len(points) - 1)])
        t = (c - a).normalized()
        u = t.cross(Vector((0, 1, 0)))
        u = u.normalized() if u.length > 1e-4 else Vector((1, 0, 0))
        w = t.cross(u)
        k = r * (.35 + .65 * sin(pi * (i + .5) / len(points))) if ends else r
        for j in range(n):
            q = Vector(p) + (u * cos(2 * pi * j / n) + w * sin(2 * pi * j / n)) * k
            verts.append(tuple(q))
        if i:
            faces += [((i - 1) * n + j, (i - 1) * n + (j + 1) % n, i * n + (j + 1) % n, i * n + j) for j in range(n)]
    faces += [tuple(range(n)), tuple(reversed(range(len(verts) - n, len(verts))))]
    return add(layer, verts, faces, m, **kw)
def on_face(x, z, lift=.0, jaw=1):
    """Point on the front of the face at horizontal x and height z."""
    lo = Vector((x / .76, -1, z / 1.06))
    for _ in range(30):
        d = lo.normalized()
        p = face(d, jaw)
        lo.x += (x - p[0]) * .8
        lo.z += (z - p[2]) * .8
    p = face(lo.normalized(), jaw)
    return p[0], p[1] - lift, p[2]

def head(layer, jaw, m):
    v, f = BALL
    add(layer, [face(d, jaw) for d in v], f, m)
    nose = [(0, -.80, .20), (-.075, -.80, .02), (.075, -.80, .02), (0, -1.13, -.20), (-.155, -.86, -.25), (.155, -.86, -.25), (0, -.84, -.31), (-.05, -.93, .02), (.05, -.93, .02)]
    add(layer, nose, [(0, 7, 8), (0, 1, 7), (0, 8, 2), (7, 3, 8), (1, 4, 7), (7, 4, 3), (8, 3, 5), (2, 8, 5), (3, 4, 6), (3, 6, 5)], m)
    for s in (-1, 1):
        ellipsoid(layer, (s * .77, .06, -.02), (.09, .17, .23), m)
    ring = 12
    neck = [(r * cos(2 * pi * i / ring), .16 + .9 * r * sin(2 * pi * i / ring), z) for z, r in [(-.55, .44), (-1.0, .43), (-1.5, .60)] for i in range(ring)]
    add(layer, neck, [(k * ring + i, k * ring + (i + 1) % ring, (k + 1) * ring + (i + 1) % ring, (k + 1) * ring + i) for k in range(2) for i in range(ring)], m)
for jaw in range(3):
    head(f'head{jaw}', jaw, pale)
head('mask', 1, hold)

# Shirts: plain crew neck, collar, hoop, and a coach's jacket.
def torso(layer, m):
    v, f = BALL
    add(layer, [(x * 1.62 * (1 - .12 * max(0, z)), .22 + y * .72, -1.86 + z * .92) for x, y, z in v], f, m, turn=TURN * .5)
def ring(layer, r, z, thick, m, open_front=0, depth=.0):
    pts = []
    for i in range(33):
        a = -pi / 2 + open_front + (2 * pi - 2 * open_front) * i / 32
        front = max(0, -sin(a))
        pts.append((r * cos(a), .16 + r * .92 * sin(a), z - depth * front ** 3))
    tube(layer, pts, thick, m, ends=False)
for k in range(4):
    torso(f'shirt{k}', pale)
# The neck disappears behind the collar.
torso('body', hold)
ring('body', .52, -1.08, .08, hold)
ring('shirt0', .52, -1.08, .075, white)
ring('shirt1', .52, -1.02, .10, white, .35, .25)
ring('shirt2', .52, -1.08, .075, pale)
hoop = [(x * 1.66 * (1 - .12 * max(0, z)), .22 + y * .77, -1.86 + z * .92) for x, y, z in BALL[0]]
add('shirt2', hoop, [f for f in BALL[1] if all(.02 < BALL[0][i][2] < .50 for i in f)], white, turn=TURN * .5)
ring('shirt3', .54, -.98, .12, dark, .30, .40)
tube('shirt3', [(0, -.44, -1.30), (0, -.53, -1.6), (0, -.56, -2.1)], .035, dark, turn=TURN * .5, ends=False)

# Wrinkles in two stages, drawn with transparency.
for stage in range(2):
    layer = f'fold{stage}'
    for s in (-1, 1):
        tube(layer, [on_face(s * x, z, .012) for x, z in [(.17, -.26), (.25, -.36), (.29, -.46), (.28, -.56)][:3 + stage]], .013 + .006 * stage, ink)
        tube(layer, [on_face(s * x, z, .012) for x, z in [(.17, -.055), (.27, -.085), (.39, -.05)]], .010 + .005 * stage, ink)
    for z in [.52, .62][:1 + stage]:
        tube(layer, [on_face(x / 10, z + .015 * cos(x), .012) for x in range(-3, 4)], .010 + .004 * stage, ink)
    if stage:
        for s in (-1, 1):
            tube(layer, [on_face(s * x, z, .012) for x, z in [(.50, .10), (.57, .13)]], .012, ink)
            tube(layer, [on_face(s * .055, z, .012) for z in (.24, .31, .37)], .011, ink)

# Eyes, brows and mouths in three moods each.
for k, (w, h) in enumerate([(.135, .088), (.145, .072), (.125, .100)]):
    for s in (-1, 1):
        x, y, z = on_face(s * .285, .075)
        ellipsoid(f'eyes{k}', (x, y + .035, z), (w, .085, h), white, BALL, smooth=True)
        ellipsoid(f'eyes{k}', (x + .012, y - .035, z + .004), (.062, .035, .066), dark, BALL, smooth=True)
        ellipsoid(f'eyes{k}', (x - .012, y - .068, z + .028), (.015, .01, .015), white, BEAD, smooth=True)
        lid = [on_face(s * (.285 + dx), .075 + h * (1.0 - (dx / w) ** 2 * .75), .03) for dx in [-w, -w / 2, 0, w / 2, w]]
        tube(f'eyes{k}', lid, .019, dark)
for k, (lift, bend, r) in enumerate([(.26, .035, .034), (.245, -.005, .046), (.275, .06, .028)]):
    for s in (-1, 1):
        tube(f'brow{k}', [on_face(s * x, lift + bend * sin(pi * (x - .13) / .36) - .02 * (x > .4), .028) for x in (.13, .21, .29, .37, .46)], r, pale)
for k, (smile, r) in enumerate([(.0, .026), (.055, .024), (-.028, .028)]):
    pts = [on_face(x / 100, -.50 + smile * (x / 20) ** 2, .018) for x in range(-20, 21, 5)]
    tube(f'mouth{k}', pts, r, lips)
    tube(f'mouth{k}', [(x * .96, y - .022, z + .004) for x, y, z in pts], .009, dark)

# Beards follow the jaw. Hair is a shell around the skull, cut along a hairline.
def shell(layer, jaw, keep, thick, m=pale, rough=.0, seed=1, base=SPHERE):
    v, f = base
    rnd = random.Random(seed)
    out, depth = [], []
    for d in v:
        t = keep(d)
        depth.append(t)
        p = Vector(face(d, jaw))
        n = Vector(d)
        grow = thick(d) * min(1, max(0, t) * 5) + rough * (rnd.random() - .5) * (t > 0)
        out.append(tuple(p + n * (grow if t > 0 else -.04)))
    add(layer, out, [q for q in f if max(depth[i] for i in q) > 0], m)
def beard_zone(d, inner):
    """Sideburns at the ears, cheeks free, then along the jaw and around the mouth."""
    x, y, z = d
    if y > .22:
        return -1
    side = max(0, min(1, (abs(x) - .30) / .55))
    edge = -.47 + .46 * side ** 1.7
    return min(edge - z, .8 - y) - inner * gauss(x, (z + .47) * 1.6, .17)
for jaw in range(3):
    # stubble, moustache, goatee, full beard
    shell(f'beard{jaw}0', jaw, lambda d: beard_zone(d, 0), lambda d: .012)
    tube(f'beard{jaw}1', [on_face(x / 100, -.385 - .055 * (abs(x) / 23) ** 1.6, .045, jaw) for x in range(-23, 24, 4)], .052, pale)
    shell(f'beard{jaw}2', jaw, lambda d: .32 - math.hypot(d[0] * 1.2, d[2] + .78) if d[1] < 0 else -1, lambda d: .10)
    tube(f'beard{jaw}2', [on_face(x / 100, -.385 - .06 * (abs(x) / 21) ** 1.6, .035, jaw) for x in range(-21, 22, 4)], .038, pale)
    shell(f'beard{jaw}3', jaw, lambda d: beard_zone(d, .25), lambda d: .08 + .10 * max(0, -d[2] - .5), rough=.03)
    tube(f'beard{jaw}3', [on_face(x / 100, -.385 - .06 * (abs(x) / 24) ** 1.6, .045, jaw) for x in range(-24, 25, 4)], .055, pale)

def hairline(front, temple=.10, side=-.16, nape=-.45):
    """Positive where hair grows: front edge height, temple recession, sides and nape."""
    def keep(d):
        x, y, z = d
        a = max(0, min(1, (y + .62) / .85))
        a = a * a * (3 - 2 * a)
        edge = front + temple * min(1, (abs(x) / .5) ** 2) * (1 - a)
        if y > -.35 and abs(x) > .45:
            edge = min(edge, front + (side - front) * min(1, (y + .35) / .22))
        edge = edge * (1 - a) + (nape if abs(x) < .75 or y > .3 else side) * a
        return z - edge
    return keep
top = lambda base, extra: (lambda d: base + extra * max(0, d[2]) ** 2)
def quiff(d):
    return .07 + .26 * max(0, d[2]) ** 2 * max(0, min(1, .55 - d[1]))
styles = [
    lambda n: shell(n, 1, hairline(.50), top(.025, .02)),                                       # cropped
    lambda n: shell(n, 1, hairline(.47), top(.05, .12), rough=.02),                              # short
    lambda n: shell(n, 1, hairline(.50, .02), quiff, rough=.02),                                 # quiff
    lambda n: shell(n, 1, hairline(.44), top(.05, .20), rough=.16, base=BALL),                   # tousled
    lambda n: shell(n, 1, hairline(.56, .30), top(.03, .05)),                                    # receding
    lambda n: shell(n, 1, hairline(1.4, 0, -.12, -.45), lambda d: .06),                          # horseshoe
    lambda n: (shell(n, 1, hairline(.46, .05), top(.05, .06)), ellipsoid(n, (0, .55, 1.05), (.24, .24, .22), pale, BALL)),  # bun
    lambda n: shell(n, 1, hairline(.40, .0, -.42, -.75), lambda d: .10 + .10 * max(0, .4 - d[2]) * (abs(d[0]) > .5), rough=.02),  # long
    None,                                                                                        # curls
    lambda n: shell(n, 1, lambda d: min(hairline(.42)(d), .26 - abs(d[0])), top(.10, .24), rough=.03),  # crest
    lambda n: shell(n, 1, lambda d: hairline(.44 + .22 * (d[0] + .2), .0)(d), lambda d: .06 + .13 * max(0, d[2]) * (1.1 + d[0] * -.8), rough=.02),  # side parting
    lambda n: (shell(n, 1, hairline(.40, .02, -.05, -.40), top(.03, .03)), shell(n, 1, lambda d: d[2] - .52, top(.12, .16), rough=.05)),  # undercut
]
for k, build in enumerate(styles):
    name = f'hair{k}'
    if build:
        build(name)
        continue
    rnd, keep = random.Random(8), hairline(.42)
    for d in BALL[0]:
        if keep(d) > 0 and rnd.random() < .62:
            p = Vector(face(d)) + Vector(d) * .10
            r = .15 + .05 * rnd.random()
            ellipsoid(name, tuple(p), (r, r, r), pale)

for s in (-1, 1):
    x, y, z = on_face(s * .285, .06)
    tube('glasses', [(x + .19 * cos(2 * pi * i / 24), y - .11 + .03 * abs(cos(2 * pi * i / 24)), z + .15 * sin(2 * pi * i / 24)) for i in range(25)], .017, dark, ends=False)
    tube('glasses', [(x + s * .19, y - .09, z + .02), (s * .72, -.45, .06), (s * .80, .0, .06)], .016, dark, ends=False)
tube('glasses', [(-.10, -1.02, .09), (0, -1.05, .11), (.10, -1.02, .09)], .016, dark, ends=False)

order = [f'shirt{k}' for k in range(4)] + [f'head{k}' for k in range(3)] + ['fold0', 'fold1'] \
    + [f'eyes{k}' for k in range(3)] + [f'brow{k}' for k in range(3)] + [f'mouth{k}' for k in range(3)] \
    + [f'hair{k}' for k in range(12)] + [f'beard{j}{k}' for j in range(3) for k in range(4)] + ['glasses']
assert len(order) <= COLUMNS * ROWS
sheet = np.zeros((TILE * ROWS, TILE * COLUMNS, 4), dtype=np.float32)
folder = tempfile.mkdtemp()
only = os.environ.get('ONLY')
for i, name in enumerate(order):
    if only and not name.startswith(tuple(only.split(','))):
        continue
    masked = name.startswith(('hair', 'glasses', 'eyes', 'fold'))
    for key, objects in layers.items():
        for o in objects:
            o.hide_render = not (key == name or masked and key == 'mask' or name.startswith('head') and key == 'body')
    sc.render.filepath = os.path.join(folder, f'{name}.png')
    b.ops.render.render(write_still=True)
    img = b.data.images.load(sc.render.filepath)
    px = np.array(img.pixels[:], dtype=np.float32).reshape(TILE, TILE, 4)
    px[..., :3] *= px[..., 3:]  # the interface blends premultiplied colours
    row, col = i // COLUMNS, i % COLUMNS
    sheet[(ROWS - 1 - row) * TILE:(ROWS - row) * TILE, col * TILE:(col + 1) * TILE] = px
out = b.data.images.new('portraits', TILE * COLUMNS, TILE * ROWS, alpha=True)
out.pixels = sheet.ravel()
out.filepath_raw = os.path.join(os.getcwd(), 'assets', 'portraits.png')
out.file_format = 'PNG'
out.save()
print('Saved', out.filepath_raw)
