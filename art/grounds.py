"""Render the angled view of the club grounds: landscapes, and every building as a layer.

Run from the project root:
  blender -b -P art/grounds.py                 everything
  blender -b -P art/grounds.py -- test 3       one picture with all buildings at level 3
  blender -b -P art/grounds.py -- pack FOLDER  only pack layers that have been rendered before
Writes assets/grounds/{summer,autumn,snow}.jpg, parts.png, parts-snow.png and parts.json.
"""
import bpy as b, math, random, os, sys, json, tempfile
import numpy as np
from math import sin, cos, pi, radians
from mathutils import Vector

W, H = 2240, 716
args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
TURN, TILT = radians(12), radians(33)
right = Vector((cos(TURN), sin(TURN), 0))
depth = Vector((-sin(TURN), cos(TURN), 0))
PLACES = {  # on the screen: to the right, into the depth
    "stadium": (0, 2), "academy": (-118, 26), "training": (116, 30),
    "medical": (-119, -35), "scouting": (121, -50),
}
os.makedirs("assets/grounds", exist_ok=True)


class Scene:
    def __init__(self, light):
        b.ops.wm.read_factory_settings(use_empty=True)
        self.light, self.snow = light, light == "snow"
        sc = self.sc = b.context.scene
        sc.render.engine = "CYCLES"
        sc.cycles.samples = 20
        sc.cycles.max_bounces = 3
        sc.cycles.use_denoising = True
        sc.render.resolution_x, sc.render.resolution_y = W, H
        sc.view_settings.view_transform = "Standard"
        sc.world = b.data.worlds.new("Himmel")
        sc.world.use_nodes = True
        back = sc.world.node_tree.nodes["Background"]
        back.inputs[0].default_value = {
            "summer": (.42, .55, .70, 1), "autumn": (.50, .50, .52, 1),
            "snow": (.56, .62, .72, 1)}[light]
        back.inputs[1].default_value = .85
        self.mats, self.groups, self.layer, self.objects = {}, {}, None, {}
        angle, strength, color = {
            "summer": ((.75, -.35, .5), 2.6, (1, .97, .9)),
            "autumn": ((.95, -.45, .5), 2.6, (1, .84, .62)),
            "snow": ((.90, -.40, .5), 1.7, (.93, .95, 1))}[light]
        b.ops.object.light_add(type="SUN", rotation=angle)
        sun = b.context.object.data
        sun.energy, sun.angle, sun.color = strength, .06, color
        aim = Vector((0, 0, 4))
        view = (depth * cos(TILT) - Vector((0, 0, 1)) * sin(TILT)).normalized()
        b.ops.object.camera_add(location=aim - view * 400)
        cam = b.context.object
        cam.rotation_euler = view.to_track_quat("-Z", "Y").to_euler()
        cam.data.type, cam.data.ortho_scale, cam.data.clip_end = "ORTHO", 330, 1200
        sc.camera = cam

    def mat(self, c, glow=0., bare=False):
        """A plain colour. In winter everything that faces the sky carries snow."""
        key = (*c, glow, bare)
        if key in self.mats:
            return self.mats[key]
        m = b.data.materials.new("Farbe")
        m.use_nodes = True
        t = m.node_tree
        n = t.nodes["Principled BSDF"]
        n.inputs["Base Color"].default_value = (*c, 1)
        n.inputs["Roughness"].default_value = .75
        if glow:
            n.inputs["Emission Color"].default_value = (*c, 1)
            n.inputs["Emission Strength"].default_value = glow
        if self.snow and not bare:
            geo = t.nodes.new("ShaderNodeNewGeometry")
            split = t.nodes.new("ShaderNodeSeparateXYZ")
            step = t.nodes.new("ShaderNodeMapRange")
            step.inputs["From Min"].default_value = .45
            step.inputs["From Max"].default_value = .7
            step.inputs["To Max"].default_value = .93
            mix = t.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            t.links.new(geo.outputs["Normal"], split.inputs[0])
            t.links.new(split.outputs["Z"], step.inputs["Value"])
            t.links.new(step.outputs["Result"], mix.inputs["Factor"])
            mix.inputs["A"].default_value = (*c, 1)
            mix.inputs["B"].default_value = (.84, .88, .95, 1)
            t.links.new(mix.outputs["Result"], n.inputs["Base Color"])
        self.mats[key] = m
        return m

    # Geometry goes to the current layer, relative to the current place.
    def start(self, layer, place=(0, 0)):
        self.layer = layer
        self.origin = right * place[0] + depth * place[1]

    def box(self, x, y, z, w, h, d, c, **k):
        """Centre on the ground plan, z is the lower edge."""
        v, f = self.groups.setdefault((self.layer, self.mat(c, **k)), ([], []))
        i = len(v)
        x, y = x + self.origin.x, y + self.origin.y
        v.extend((x + a * w / 2, y + e * h / 2, z + u * d)
                 for u in (0, 1) for a, e in [(-1, -1), (1, -1), (1, 1), (-1, 1)])
        f.extend(tuple(i + j for j in face) for face in [
            (3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)])

    def gable(self, x, y, z, w, h, rise, c, along="x"):
        v, f = self.groups.setdefault((self.layer, self.mat(c)), ([], []))
        i = len(v)
        x, y = x + self.origin.x, y + self.origin.y
        if along == "x":
            pts = [(-w / 2, -h / 2, 0), (w / 2, -h / 2, 0), (w / 2, h / 2, 0), (-w / 2, h / 2, 0),
                   (-w / 2, 0, rise), (w / 2, 0, rise)]
            faces = [(0, 1, 5, 4), (2, 3, 4, 5), (0, 4, 3), (1, 2, 5), (3, 2, 1, 0)]
        else:
            pts = [(-w / 2, -h / 2, 0), (w / 2, -h / 2, 0), (w / 2, h / 2, 0), (-w / 2, h / 2, 0),
                   (0, -h / 2, rise), (0, h / 2, rise)]
            faces = [(0, 4, 5, 3), (1, 2, 5, 4), (0, 1, 4), (2, 3, 5), (3, 2, 1, 0)]
        v.extend((x + p[0], y + p[1], z + p[2]) for p in pts)
        f.extend(tuple(i + j for j in face) for face in faces)

    def ball(self, x, y, z, r, c, squash=1.):
        b.ops.mesh.primitive_ico_sphere_add(
            subdivisions=2, radius=r, location=(x + self.origin.x, y + self.origin.y, z))
        o = b.context.object
        o.scale.z = squash
        o.data.materials.append(self.mat(c))
        self.objects.setdefault(self.layer, []).append(o)

    def finish(self):
        for (layer, m), (v, f) in self.groups.items():
            mesh = b.data.meshes.new("Teil")
            mesh.from_pydata(v, [], f)
            mesh.materials.append(m)
            mesh.update()
            o = b.data.objects.new("Teil", mesh)
            self.sc.collection.objects.link(o)
            self.objects.setdefault(layer, []).append(o)
        self.groups = {}

    def show(self, layers):
        for name, objects in self.objects.items():
            for o in objects:
                o.hide_render = name not in layers


WHITE, GREY, DARK = (.86, .87, .84), (.36, .39, .41), (.06, .08, .10)
GLASS, LIME, TEAL = (.16, .34, .46), (.45, .72, .12), (.03, .32, .31)
RED, WOOD, BRICK, STEEL = (.52, .13, .08), (.34, .20, .10), (.48, .24, .16), (.50, .55, .60)
SAND = (.46, .38, .26)


def nature(s):
    return {
        "summer": ((.060, .235, .065), [(.03, .14, .04), (.06, .20, .04), (.10, .25, .05)]),
        "autumn": ((.135, .205, .060), [(.38, .17, .02), (.46, .25, .03), (.26, .10, .02), (.12, .16, .04)]),
        "snow": ((.20, .26, .20), [(.10, .14, .12), (.16, .18, .17), (.08, .13, .11)]),
    }[s.light]


def pitch(s, x, y, w, h, stripes=12, goals=True):
    grass = [(.050, .290, .095), (.040, .240, .078)]
    for i in range(stripes):
        s.box(x + (i - stripes / 2 + .5) * w / stripes, y, .05, w / stripes, h, .12,
              grass[i % 2], bare=True)
    line = (.95, .96, .92)
    t = max(.35, w / 260)
    for a in (-1, 1):
        s.box(x, y + a * h * .46, .18, w * .94, t, .05, line, bare=True)
        s.box(x + a * w * .47, y, .18, t, h * .92, .05, line, bare=True)
        s.box(x + a * w * .33, y, .18, t, h * .52, .05, line, bare=True)
        for e in (-1, 1):
            s.box(x + a * w * .40, y + e * h * .26, .18, w * .14, t, .05, line, bare=True)
        if goals:
            g = max(3., h * .11)
            s.box(x + a * w * .48, y, 2.2, .5, g, .35, WHITE)
            for e in (-1, 1):
                s.box(x + a * w * .48, y + e * g / 2, .1, .35, .35, 2.4, WHITE)
    s.box(x, y, .18, t, h * .92, .05, line, bare=True)
    n = 28
    for i in range(n):
        a = 2 * pi * i / n
        s.box(x + cos(a) * h * .135, y + sin(a) * h * .135, .18, t * 1.6, t * 1.6, .05, line, bare=True)


def mast(s, x, y, tall=16., wide=3.4):
    s.box(x, y, 0, .5, .5, tall, STEEL)
    s.box(x, y, tall, wide, .7, 1.5, DARK)
    s.box(x, y - .5, tall + .2, wide * .86, .3, 1.1, (.95, .97, .9), glow=.6, bare=True)


def windows(s, x, y, z, w, n, c=GLASS, tall=1.5):
    """A row of windows on the side that faces the camera."""
    for i in range(n):
        s.box(x + (i - n / 2 + .5) * w / n, y, z, w / n * .62, .16, tall, c, bare=True)


def house(s, x, y, w, h, tall, wall, roof, rise=2.6, along="x", n=4):
    s.box(x, y, 0, w, h, tall, wall)
    if rise:
        s.gable(x, y, tall, w + 1.2, h + 1.2, rise, roof, along)
    else:
        s.box(x, y, tall, w + .6, h + .6, .5, roof)
    windows(s, x, y - h / 2 - .05, tall * .38, w * .9, n, tall=tall * .36)
    s.box(x + w * .32, y - h / 2 - .1, 0, 1.3, .2, 2.2, DARK, bare=True)


def block(s, x, y, w, h, floors, wall=WHITE, n=8, c=GLASS):
    s.box(x, y, 0, w, h, floors * 3.4 + .8, wall)
    s.box(x, y, floors * 3.4 + .8, w + .5, h + .5, .5, GREY)
    for k in range(floors):
        windows(s, x, y - h / 2 - .05, 1. + k * 3.4, w * .94, n, c, 1.9)
        for i in range(max(2, int(h / 4))):
            m = max(2, int(h / 4))
            s.box(x - w / 2 - .05, y + (i - m / 2 + .5) * h / m * .94, 1. + k * 3.4,
                  .16, h / m * .6, 1.9, c, bare=True)


def people(s, n, x, y, w, h, rnd, z=.1):
    for _ in range(n):
        a, e = x + rnd.uniform(-w, w) / 2, y + rnd.uniform(-h, h) / 2
        s.box(a, e, z, .8, .6, 1.7, rnd.choice([TEAL, RED, WHITE, DARK, (.9, .5, .1), LIME]))
        s.box(a, e, z + 1.7, .5, .5, .5, (.60, .38, .25), bare=True)


def stand(s, side, along, length, rows, near, rise, roof, rnd, colours, shift=0.):
    """Steps with seats beside the pitch, an outer wall and sometimes a roof."""
    for j in range(rows):
        d, z = near + j * 1.1, .6 + j * rise
        c = colours[(j // 3) % len(colours)]
        if along == "x":
            s.box(shift, side * d, 0, length, 1.1, z, c)
        else:
            s.box(side * d, shift, 0, 1.1, length, z, c)
    out, top = near + rows * 1.1, .6 + rows * rise
    if along == "x":
        s.box(shift, side * (out + .3), 0, length, .7, top + 1.2, WHITE)
        if side < 0 and top > 3:
            # The side that faces the road: entrances, windows and a band in club colours
            s.box(shift, -(out + .75), top - .4, length, .2, .9, LIME, bare=True)
            windows(s, shift, -(out + .75), .9, length * .96, int(length / 5), GLASS, min(3.4, top * .5))
    else:
        s.box(side * (out + .3), shift, 0, .7, length, top + 1.2, WHITE)
    if roof:
        d, deep = near + rows * 1.1 * .58, rows * 1.1 * .95
        if along == "x":
            s.box(shift, side * d, top + 3.4, length + 1.5, deep, .5, roof)
        else:
            s.box(side * d, shift, top + 3.4, deep, length + 1.5, .5, roof)
        n = max(3, int(length / 11))
        for i in range(n):
            t = shift + (i - (n - 1) / 2) * (length - 2) / (n - 1)
            if along == "x":
                s.box(t, side * out, 0, .5, .5, top + 3.6, STEEL)
            else:
                s.box(side * out, t, 0, .5, .5, top + 3.6, STEEL)


def stadium(s, level):
    rnd = random.Random(level)
    if level >= 2:
        s.box(0, 0, 0, 124 + level * 6, 86 + level * 7, .06, GREY)
    pitch(s, 0, 0, 105, 68, 16)
    if level == 0:
        for side in (-1, 1):
            s.box(0, side * 36.5, .9, 109, .25, .25, WHITE)
            for i in range(28):
                s.box((i - 13.5) * 4, side * 36.5, 0, .25, .25, 1., WHITE)
        house(s, -40, 45, 17, 8, 3.6, WHITE, RED, 3.2, n=5)
        s.box(-25, 43, 0, 7, 5, .25, GREY)
        for i in range(3):
            s.box(-28 + i * 2.6, 42, .9, 1.7, 1.7, .15, [LIME, WHITE, TEAL][i])
        people(s, 16, 0, 39.5, 70, 3, rnd)
        people(s, 7, 0, -39.5, 60, 3, rnd)
        for x in (-7, 7):
            s.box(x, -38.5, 0, 6, 1.8, 2.2, TEAL)
    elif level == 1:
        stand(s, 1, "x", 42, 5, 37, .55, TEAL, rnd, [GREY, LIME])
        house(s, -40, 45, 20, 9, 3.8, WHITE, RED, 3.4, n=6)
        house(s, 40, 44, 12, 7, 3.4, WOOD, GREY, 2.2, n=3)
        s.box(0, -36.5, 0, 109, .3, 1.2, WHITE)
        for x in (-8, 8):
            s.box(x, -38.5, 0, 7, 1.8, 2.3, TEAL)
        people(s, 14, 0, -40.5, 80, 2, rnd)
        for a in (-1, 1):
            for e in (-1, 1):
                mast(s, a * 56, e * 38, 15)
    elif level == 2:
        stand(s, 1, "x", 92, 9, 37, .7, TEAL, rnd, [GREY, LIME, GREY])
        stand(s, -1, "x", 84, 6, 37, .6, None, rnd, [GREY, WHITE])
        stand(s, -1, "y", 52, 6, 56, .6, None, rnd, [GREY])
        stand(s, 1, "y", 52, 6, 56, .6, None, rnd, [GREY])
        for a in (-1, 1):
            for e in (-1, 1):
                mast(s, a * 62, e * 45, 22, 5)
    elif level == 3:
        seats = [TEAL, LIME, TEAL]
        for side in (-1, 1):
            stand(s, side, "x", 112, 13 if side > 0 else 9, 37, .85, WHITE if side > 0 else None, rnd, seats)
            stand(s, side, "y", 70, 11, 56, .85, WHITE, rnd, seats)
        for a in (-1, 1):
            for e in (-1, 1):
                mast(s, a * 68, e * 52, 30, 7)
    else:
        seats = [TEAL, TEAL, LIME]
        # A closed bowl: the corners are filled with turned blocks.
        for side in (-1, 1):
            rows = 17 if side > 0 else 11
            stand(s, side, "x", 110, rows, 37, 1.05, WHITE if side > 0 else None, rnd, seats)
            stand(s, side, "y", 72, 14, 56, 1.05, WHITE, rnd, seats)
        for a in (-1, 1):
            for e in (-1, 1):
                # Stair towers close the corners.
                tall = 21 if e > 0 else 14
                s.box(a * 63, e * 45, 0, 13, 13, tall, WHITE)
                s.box(a * 63, e * 45, tall, 13.6, 13.6, .6, GREY)
                s.box(a * 63, e * 45 - 6.6, 2, 3.4, .2, tall - 4, GLASS, bare=True)
                mast(s, a * 74, e * 55, 36, 9)
        # The main stand with its glass front and the board above it
        s.box(0, 57.5, 0, 90, 4, 22, WHITE)
        s.box(0, 40, 23.2, 24, .8, 6.4, DARK)
        s.box(0, 39.5, 23.7, 22.6, .3, 5.4, (.05, .22, .40), glow=.25, bare=True)


def plot(s, w, h):
    """An empty piece of land waiting for a building."""
    s.box(0, 0, 0, w, h, .08, SAND)
    for a in (-1, 1):
        for e in (-1, 1):
            s.box(a * w / 2, e * h / 2, 0, .5, .5, 1.8, WOOD)
        s.box(0, a * h / 2, 1.3, w, .16, .16, WHITE)
        s.box(a * w / 2, 0, 1.3, .16, h, .16, WHITE)


def academy(s, level):
    rnd = random.Random(20 + level)
    if level == 0:
        return plot(s, 30, 18)
    if level == 1:
        pitch(s, 6, -8, 36, 22, 8)
        house(s, -14, 12, 14, 8, 3.4, WHITE, TEAL, 2.6, n=4)
        people(s, 6, 6, -8, 26, 14, rnd)
    elif level == 2:
        pitch(s, 6, -10, 42, 25, 8)
        house(s, -12, 13, 26, 10, 4.4, WHITE, TEAL, 3.2, n=7)
        mast(s, 29, 4, 11, 2.6)
        people(s, 9, 6, -10, 32, 18, rnd)
    elif level == 3:
        pitch(s, 4, -14, 46, 27, 10)
        block(s, -8, 13, 36, 11, 2, WHITE, 9)
        s.box(-8, 7.3, 7.6, 20, .3, 1.3, LIME, bare=True)
        mast(s, 30, 2, 13, 3)
        mast(s, -22, -29, 13, 3)
        people(s, 11, 4, -14, 36, 20, rnd)
    else:
        pitch(s, 6, -16, 48, 28, 10)
        block(s, -12, 15, 42, 12, 3, WHITE, 11)
        block(s, 19, 18, 16, 18, 2, WHITE, 4)
        s.box(-12, 8.8, 11, 24, .3, 1.5, LIME, bare=True)
        s.box(-28, -14, 0, 14, 22, .2, (.10, .30, .48), bare=True)
        mast(s, 33, 0, 14, 3.4)
        mast(s, -19, -32, 14, 3.4)
        people(s, 14, 6, -16, 38, 22, rnd)


def training(s, level):
    rnd = random.Random(40 + level)
    if level == 0:
        return plot(s, 34, 20)
    if level == 1:
        pitch(s, 0, -2, 46, 29, 8)
        mast(s, 26, 14, 12, 2.6)
        house(s, -18, 18, 9, 6, 3, WOOD, GREY, 1.8, n=2)
    elif level == 2:
        pitch(s, -2, -4, 56, 35, 10)
        for a in (-1, 1):
            mast(s, a * 30 - 2, 16, 14, 3)
        house(s, -14, 20, 20, 8, 4, WHITE, TEAL, 2.4, n=5)
    elif level == 3:
        pitch(s, -2, -8, 58, 36, 10)
        for a in (-1, 1):
            mast(s, a * 31 - 2, 12, 16, 3.4)
            mast(s, a * 31 - 2, -27, 16, 3.4)
        block(s, -10, 20, 34, 12, 2, WHITE, 8)
        s.box(18, 20, 0, 16, 12, 5, STEEL)
    else:
        pitch(s, -4, -12, 58, 36, 10)
        for a in (-1, 1):
            mast(s, a * 31 - 4, 8, 17, 3.6)
            mast(s, a * 31 - 4, -31, 17, 3.6)
        # Indoor hall with a curved roof
        n = 12
        for i in range(n):
            a, e = pi * i / n, pi * (i + 1) / n
            y = 24 + 11 * (cos(a) + cos(e)) / 2
            z = 11 * (sin(a) + sin(e)) / 2
            s.box(-12, y, 0, 40, 11 * abs(cos(a) - cos(e)) + .1, max(z, .6), WHITE if i % 2 else STEEL)
        block(s, 21, 22, 20, 14, 2, WHITE, 5)
    people(s, 8 + level * 2, -2, -8, 40, 22, rnd)
    for i in range(6):
        s.box(-14 + i * 3, -6, .2, .6, .6, .9, (.95, .42, .05))


def cross(s, x, y, z, k):
    s.box(x, y, z + k, 3 * k, .25, k, (.10, .55, .25), bare=True)
    s.box(x, y, z, k, .26, 3 * k, (.10, .55, .25), bare=True)


def medical(s, level):
    if level == 0:
        return plot(s, 18, 11)
    if level == 1:
        s.box(0, 0, 0, 12, 5.5, 3.4, WHITE)
        s.box(0, 0, 3.4, 12.6, 6, .3, TEAL)
        windows(s, -2, -2.8, 1.2, 7, 3)
        cross(s, 4, -2.9, .9, .6)
    elif level == 2:
        house(s, 0, 0, 20, 9, 4, WHITE, TEAL, 2.8, n=5)
        cross(s, -12, -4, .6, .8)
        s.box(-12, -3.8, 0, .4, .3, 4, STEEL)
    elif level == 3:
        block(s, 0, 0, 27, 12, 2, WHITE, 7)
        cross(s, 0, -6.2, 7.9, .9)
        s.box(18, -2, 0, 9, 8, .2, (.10, .42, .56), bare=True)
    else:
        block(s, -4, 2, 32, 14, 3, WHITE, 8)
        block(s, 19, -1, 14, 11, 1, WHITE, 4)
        cross(s, -4, -5.3, 11.3, 1.1)
        s.box(19, -1, 4.8, 9, 6, .2, (.10, .42, .56), bare=True)


def dish(s, x, y, z, r):
    s.box(x, y, z, .3, .3, r * 1.2, STEEL)
    s.ball(x, y, z + r * 1.6, r, WHITE, .45)


def scouting(s, level):
    if level == 0:
        return plot(s, 16, 11)
    if level == 1:
        house(s, 0, 0, 11, 6, 3.2, WOOD, GREY, 2.2, n=3)
        s.box(4, 1, 3.4, .25, .25, 5, STEEL)
    elif level == 2:
        house(s, 0, 0, 18, 8, 4, BRICK, GREY, 2.6, n=5)
        dish(s, 12, 1, 0, 1.4)
    elif level == 3:
        block(s, 0, 0, 22, 11, 2, BRICK, 6)
        dish(s, 5, 1, 8, 1.7)
        dish(s, -5, 2, 8, 1.2)
    else:
        block(s, 3, 1, 26, 12, 2, WHITE, 7)
        s.box(-9, 2, 0, 10, 10, 19, GLASS)
        for k in range(5):
            s.box(-9, 2, 3.4 + k * 3.5, 10.4, 10.4, .4, WHITE)
        dish(s, 6, 2, 8, 2.)
        dish(s, -9, 2, 19, 1.7)


def site(s, name):
    """A crane, scaffolding and sand beside the facility."""
    big = name == "stadium"
    x, y = {"stadium": (-46, 50), "academy": (14, 20), "training": (22, 22),
            "medical": (14, 5), "scouting": (13, 5)}[name]
    tall = 38 if big else 20
    yellow = (.90, .58, .04)
    s.box(x, y, 0, 1.3, 1.3, tall, yellow)
    s.box(x + tall * .28, y, tall, tall * .95, 1.1, 1.1, yellow)
    s.box(x - tall * .22, y, tall - 1.4, 3, 1.8, 1.8, GREY)
    s.box(x + tall * .62, y, tall * .45, .15, .15, tall * .55, DARK)
    s.box(x + tall * .62, y, tall * .45 - 1.4, 3.4, 1.4, 1.4, BRICK)
    w = 22 if big else 11
    for i in range(5):
        for z in range(3 if big else 2):
            s.box(x + 5 + i * w / 4, y - 4, z * 3, .25, .25, 3, STEEL)
            s.box(x + 5 + w / 2, y - 4, z * 3 + 2.8, w, 1.6, .2, WOOD)
    s.ball(x - 6, y - 6, .2, 3.2 if big else 2., SAND, .6)


BUILDERS = dict(stadium=stadium, academy=academy, training=training, medical=medical, scouting=scouting)


def landscape(s):
    grass, leaves = nature(s)
    rnd = random.Random(5)
    s.start("land")
    s.box(0, 0, -1, 900, 900, 1, grass)
    # Fields and a road behind the grounds, paths between the buildings
    for i in range(26):
        p = right * rnd.uniform(-260, 260) + depth * rnd.uniform(95, 300)
        tone = [g * rnd.uniform(.75, 1.5) for g in grass]
        if s.light == "summer" and i % 4 == 0:
            tone = (.42, .36, .08)
        s.box(p.x, p.y, 0, rnd.uniform(40, 80), rnd.uniform(20, 46), .02 + i * .004, tone)
    road = (.20, .22, .24)
    s.box(0, -78, 0, 700, 7, .20, road, bare=True)
    for i in range(70):
        s.box(-240 + i * 7, -78, .20, 3, .3, .03, WHITE, bare=True)
    s.box(-82, -40, 0, 5, 72, .13, SAND)
    s.box(84, -35, 0, 5, 80, .14, SAND)
    s.box(0, -58, 0, 172, 5, .16, SAND)
    # Car park
    s.box(-40, -67, 0, 58, 12, .18, road, bare=True)
    s.box(46, -67, 0, 58, 12, .18, road, bare=True)
    for a in (-40, 46):
        for i in range(17):
            if rnd.random() < .62:
                x = a + (i - 8) * 3.3
                c = rnd.choice([RED, WHITE, DARK, STEEL, (.06, .15, .40), (.75, .55, .10)])
                y = -69 + rnd.choice([0, 5])
                s.box(x, y, .2, 1.9, 4.2, 1., c)
                s.box(x, y - .2, 1.2, 1.7, 2.2, .7, GLASS, bare=True)
    # A village with a church on the horizon
    for i in range(34):
        p = right * rnd.uniform(-170, 170) + depth * rnd.uniform(104, 138)
        w = rnd.uniform(7, 12)
        house(s, p.x, p.y, w, rnd.uniform(6, 9), rnd.uniform(3.4, 5.5),
              rnd.choice([WHITE, (.80, .72, .55), (.70, .55, .42)]),
              rnd.choice([RED, BRICK, GREY]), 3.4, rnd.choice("xy"), 3)
    p = right * -66 + depth * 118
    s.box(p.x, p.y, 0, 7, 7, 17, WHITE)
    s.gable(p.x, p.y, 17, 7.6, 7.6, 11, GREY)
    s.box(p.x + 11, p.y, 0, 16, 9, 8, WHITE)
    s.gable(p.x + 11, p.y, 8, 17, 10, 6, RED)
    # Trees: dense behind the grounds, single ones at the edges
    def tree(p, r):
        s.box(p.x, p.y, 0, r * .22, r * .22, r * 1.1, WOOD)
        c = rnd.choice(leaves)
        s.ball(p.x, p.y, r * 1.55, r, c, 1.1)
    for i in range(210):
        tree(right * rnd.uniform(-175, 175) + depth * rnd.uniform(76, 98), rnd.uniform(2.2, 4.2))
    for i in range(110):
        tree(right * rnd.uniform(-180, 180) + depth * rnd.uniform(140, 240), rnd.uniform(3, 6))
    for side in (-1, 1):
        for i in range(26):
            tree(right * side * rnd.uniform(152, 176) + depth * rnd.uniform(-80, 80), rnd.uniform(2.2, 4))
        for i in range(9):
            tree(right * side * rnd.uniform(74, 80) + depth * rnd.uniform(62, 74), rnd.uniform(2, 3.2))
    for i in range(44):
        tree(right * rnd.uniform(-175, 175) + depth * rnd.uniform(-100, -90), rnd.uniform(1.8, 3))


def build(s):
    for name, make in BUILDERS.items():
        for level in range(5):
            s.start(f"{name}-{level}", PLACES[name])
            make(s, level)
        s.start(f"{name}-site", PLACES[name])
        site(s, name)


def save(s, path, kind):
    r = s.sc.render
    r.image_settings.file_format = kind
    r.image_settings.color_mode = "RGB" if kind == "JPEG" else "RGBA"
    r.image_settings.quality = 90
    r.filepath = path
    b.ops.render.render(write_still=True)


if args and args[0] == "test":
    level = int(args[1])
    s = Scene(args[2] if len(args) > 2 else "summer")
    landscape(s)
    build(s)
    s.finish()
    s.show(["land"] + [f"{n}-{level}" for n in PLACES] + (["stadium-site"] if level == 2 else []))
    save(s, os.path.join(args[3] if len(args) > 3 else tempfile.gettempdir(), f"grounds-{level}.jpg"), "JPEG")
    sys.exit()

folder = args[1] if args and args[0] == "pack" else None
if not folder:
    for light in ["summer", "autumn", "snow"]:
        s = Scene(light)
        landscape(s)
        s.finish()
        save(s, os.path.abspath(f"assets/grounds/{light}.jpg"), "JPEG")
    folder = tempfile.mkdtemp()
    for light in ["summer", "snow"]:
        s = Scene(light)
        s.sc.render.film_transparent = True
        b.ops.mesh.primitive_plane_add(size=900, location=(0, 0, 0))
        b.context.object.is_shadow_catcher = True
        build(s)
        s.finish()
        for name in s.objects:
            s.show([name])
            save(s, os.path.join(folder, f"{light}-{name}.png"), "PNG")

names = [f"{n}-{k}" for n in PLACES for k in ["0", "1", "2", "3", "4", "site"]]
boxes, sheets = {}, {"summer": {}, "snow": {}}
for light, cut in sheets.items():
    for name in names:
        img = b.data.images.load(os.path.join(folder, f"{light}-{name}.png"))
        px = np.array(img.pixels[:], dtype=np.float32).reshape(H, W, 4)[::-1].copy()
        # Faint shade far away from a building would make every layer as wide as the picture.
        solid = px[..., 3] > .9
        px[..., 3] = np.where(solid, px[..., 3], np.clip((px[..., 3] - .10) / .90, 0, 1))
        px[..., :3] *= px[..., 3:]  # the interface blends premultiplied colours
        cut[name] = px
# Both atlases share one plan, so every part has the same place in summer and in snow.
width, x, y, row = 4096, 0, 0, 0
def outline(name):
    """Pixels that belong to a layer, without stray dots."""
    seen = (sheets["summer"][name][..., 3] > .02) | (sheets["snow"][name][..., 3] > .02)
    seen[:, seen.sum(0) < 2] = False
    seen[seen.sum(1) < 2] = False
    return seen


for name in sorted(names, key=lambda n: -np.ptp(np.nonzero(outline(n).any(1))[0])):
    seen = outline(name)
    ys, xs = np.nonzero(seen.any(1))[0], np.nonzero(seen.any(0))[0]
    x0, x1, y0, y1 = int(xs[0]), int(xs[-1]) + 1, int(ys[0]), int(ys[-1]) + 1
    w, h = x1 - x0, y1 - y0
    if x + w + 2 > width:
        x, y, row = 0, y + row + 2, 0
    boxes[name] = [x, y, w, h, x0, y0]
    x, row = x + w + 2, max(row, h)
height = y + row
for light, file in [("summer", "parts.png"), ("snow", "parts-snow.png")]:
    sheet = np.zeros((height, width, 4), dtype=np.float32)
    for name, (x, y, w, h, x0, y0) in boxes.items():
        sheet[y:y + h, x:x + w] = sheets[light][name][y0:y0 + h, x0:x0 + w]
    out = b.data.images.new(file, width, height, alpha=True)
    out.pixels = sheet[::-1].ravel()
    out.filepath_raw = os.path.abspath(f"assets/grounds/{file}")
    out.file_format = "PNG"
    out.save()
with open("assets/grounds/parts.json", "w") as f:
    json.dump({"size": [width, height], "view": [W, H], "parts": boxes}, f, indent=1, sort_keys=True)
print("Saved", width, height)
