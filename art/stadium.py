"""Render the match plates: five stadium stages in summer, autumn, snow and floodlight.

Run from the project root:
  blender -b -P art/stadium.py            all twenty plates
  blender -b -P art/stadium.py -- 3 night one plate
"""
import bpy as b, math, random, os, sys
from math import sin, cos, pi

LIGHTS = ["summer", "autumn", "snow", "night"]
args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
stages = [int(args[0])] if args else range(5)
lights = [args[1]] if len(args) > 1 else LIGHTS
os.makedirs("assets/stadium", exist_ok=True)


def plate(stage, light):
    random.seed(32 + stage)
    b.ops.wm.read_factory_settings(use_empty=True)
    sc = b.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.samples = 24 if light == "night" else 12
    sc.cycles.max_bounces = 3
    sc.cycles.use_denoising = True
    sc.render.resolution_x, sc.render.resolution_y = 2440, 1600
    sc.view_settings.view_transform = "Standard"
    sc.world = b.data.worlds.new("Himmel")
    sky, power = {
        "summer": ((.38, .47, .54), 1.),
        "autumn": ((.40, .42, .46), .95),
        "snow": ((.50, .56, .66), 1.05),
        "night": ((.010, .016, .032), 1.),
    }[light]
    sc.world.use_nodes = True
    back = sc.world.node_tree.nodes["Background"]
    back.inputs[0].default_value = (*sky, 1)
    back.inputs[1].default_value = power
    snow, night = light == "snow", light == "night"

    def mat(name, c, glow=0.):
        m = b.data.materials.new(name)
        m.use_nodes = True
        n = m.node_tree.nodes.get("Principled BSDF")
        n.inputs["Base Color"].default_value = (*c, 1)
        n.inputs["Roughness"].default_value = .8
        if glow:
            n.inputs["Emission Color"].default_value = (*c, 1)
            n.inputs["Emission Strength"].default_value = glow
        return m

    def turf(k, pale=0.):
        """Mown grass with fine noise, paler in autumn and dusted with snow in winter."""
        m = mat("Rasen", (.05, .4, .1))
        t = m.node_tree
        noise = t.nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 480
        noise.inputs["Detail"].default_value = 3
        ramp = t.nodes.new("ShaderNodeValToRGB")
        green = {"autumn": (.070, .270, .085), "snow": (.085, .285, .135)}.get(
            light, (.048, .32, .118))
        for el, v in zip(ramp.color_ramp.elements, (.5, 1.5)):
            el.color = (*[g * k * v for g in green], 1)
        t.links.new(noise.outputs["Fac"], ramp.inputs[0])
        out = ramp.outputs[0]
        if pale:
            big = t.nodes.new("ShaderNodeTexNoise")
            big.inputs["Scale"].default_value = 26
            big.inputs["Detail"].default_value = 6
            edge = t.nodes.new("ShaderNodeMapRange")
            edge.inputs["From Min"].default_value = .62 - pale * .35
            edge.inputs["From Max"].default_value = .78 - pale * .2
            edge.inputs["To Max"].default_value = .35 + pale * .6
            mix = t.nodes.new("ShaderNodeMix")
            mix.data_type = "RGBA"
            t.links.new(big.outputs["Fac"], edge.inputs["Value"])
            t.links.new(edge.outputs["Result"], mix.inputs["Factor"])
            t.links.new(out, mix.inputs["A"])
            mix.inputs["B"].default_value = (.80, .85, .92, 1)
            out = mix.outputs["Result"]
        t.links.new(out, t.nodes["Principled BSDF"].inputs["Base Color"])
        return m

    grass = [turf(k, .07 if snow else 0.) for k in (1, .82)]
    outside = turf(.72, 1. if snow else 0.)
    white = mat("Linie", (.92, .94, .85))
    stone = mat("Beton", (.60, .64, .70) if snow else (.22, .26, .26))
    path = mat("Weg", (.72, .75, .80) if snow else (.30, .25, .18))
    dark, steel, teal, amber, skin, red, blue, lime = [
        mat(str(i), c) for i, c in enumerate([
            (.018, .035, .048), (.42, .51, .55), (.018, .32, .3), (.94, .45, .05),
            (.58, .34, .19), (.7, .08, .04), (.05, .16, .46), (.42, .72, .10)])]
    board = [mat("LED", c, 2.2 if night else .55) for c in [
        (.75, .95, .25), (.10, .55, .95), (.95, .95, .95), (.95, .25, .10)]]
    clothes = [teal, teal, white, dark, dark, steel, amber, red, blue]
    groups = {}

    def box(x, y, z, w, h, d, m):
        v, f = groups.setdefault(m, ([], []))
        i = len(v)
        v.extend((x + a * w / 2, y + c * h / 2, z + e * d / 2)
                 for e in (-1, 1) for a, c in [(-1, -1), (1, -1), (1, 1), (-1, 1)])
        f.extend(tuple(i + j for j in face) for face in [
            (3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)])

    def person(x, y, z):
        box(x, y, z + .7, .5, .34, 1.3, random.choice(clothes))
        box(x, y, z + 1.45, .28, .29, .3, random.choice([dark, skin, skin, amber]))

    box(0, 0, -.15, 150, 110, .2, outside if stage < 2 else stone)
    box(0, 0, -.065, 113, 74, .1, outside if stage < 2 else grass[1])
    for i in range(16):
        box((i - 7.5) * 105 / 16, 0, -.05, 105 / 16, 71, .1, grass[i % 2])

    def line(x, y, w, h):
        box(x, y, .012, w, h, .014, white)

    def arc(x, y, r, start=0, end=2 * pi):
        curve = b.data.curves.new("Kreide", "CURVE")
        curve.dimensions = "3D"
        curve.bevel_depth = .082
        s = curve.splines.new("POLY")
        s.points.add(100)
        for i, p in enumerate(s.points):
            a = start + (end - start) * i / 100
            p.co = (x + r * cos(a), y + r * sin(a), .024, 1)
        o = b.data.objects.new("Bogen", curve)
        sc.collection.objects.link(o)
        o.data.materials.append(white)

    arc(0, 0, 9.15)
    line(0, 0, .17, 68)
    box(0, 0, .02, .44, .44, .014, white)
    for side in [-1, 1]:
        line(0, side * 34, 105, .17)
        line(52.5 * side, 0, .17, 68)
        line(41.5 * side, 0, .36, .36)
        a = pi if side == 1 else 0
        arc(side * 41.5, 0, 9.15, a - .926, a + .926)
        for depth, width in [(16.5, 40.32), (5.5, 18.32)]:
            line((52.5 - depth) * side, 0, .17, width)
            for t in [-1, 1]:
                line((52.5 - depth / 2) * side, t * width / 2, depth, .17)
        for i in range(7):
            box(side * (52.5 + i * .33), 0, 2.38 - i * .11, .045, 7.36, .045, white)
        for i in range(23):
            box(53.5 * side, (i - 11) * .333, 2.34, 2, .038, .045, white)
        box(52.5 * side, 0, 2.46, .21, 7.52, .21, white)
        for t in [-1, 1]:
            box(side * 53.5, t * 3.66, 2.4, 2, .15, .15, white)
            box(side * 52.5, t * 3.66, 1.22, .19, .19, 2.44, white)
            a = math.atan2(-t, -side)
            arc(52.5 * side, 34 * t, 1, a - pi / 4, a + pi / 4)
            box(52.5 * side, 34 * t, .8, .07, .07, 1.6, white)
            box(52.5 * side + .24, 34 * t, 1.6, .6, .35, .08, amber)

    def rail(y):
        for j in range(44):
            box((j - 21.5) * 2.6, y, .5, .09, .09, 1., steel)
        box(0, y, 1.02, 113, .11, .1, white)

    def dugout(x, y, w):
        box(x, y, 1.96, w, 1.55, .14, teal)
        for i in range(int(w / .6)):
            box(x + (i - w / 1.2 + .5) * .6, y, 2.06, .04, 1.55, .07, steel)

    def ads(long, short, lit):
        """Advertising boards: painted wood in small grounds, lit in large ones."""
        plain = [white, teal, steel, dark, amber]
        for side in [-1, 1]:
            if side in long:
                for j in range(33):
                    x = (j - 16) * 3.45
                    m = board[(j // 4 + (side > 0)) % 4] if lit else random.choice(plain)
                    box(x, side * 36.1, .55, 3.43, .22, 1.05, m)
            if short:
                for j in range(21):
                    y = (j - 10) * 3.45
                    if abs(y) < 5 and not lit:
                        continue
                    m = board[(j // 4 + (side > 0) * 2) % 4] if lit else random.choice(plain)
                    box(side * 56.1, y, .55, .22, 3.43, 1.05, m)

    def stand(side, rows, half, fill, rise, seat, along="y", first=37.6):
        """Rows of steps or seats beside the pitch, with people."""
        for j in range(rows):
            d, z = first + j * .86, j * rise
            if along == "y":
                box(0, side * d, z - .1, half * 2, .86, .27 + rise, seat if j % 2 else stone)
            else:
                box(side * d, 0, z - .1, .86, half * 2, .27 + rise, seat if j % 2 else stone)
            n = int(half * 2 / .62)
            for i in range(n):
                s = (i - n / 2 + .5) * .62
                if random.random() > fill or abs(s) % 13 < .7:
                    continue
                s += random.uniform(-.1, .1)
                if along == "y":
                    person(s, side * d, z + .15)
                else:
                    person(side * d, s, z + .15)

    def mast(x, y, big):
        box(x, y, 6, .24 + big * .2, .24 + big * .2, 12, steel)
        box(x, y, 12, 1.2, 2.9 + big * 1.6, .45, dark)
        glow = board[2] if night else steel
        for i in range(5 + big * 3):
            box(x, y + (i - 2 - big * 1.5) * .55, 12.28, .97, .45, .15, glow)

    if stage == 0:
        for side in [-1, 1]:
            rail(side * 36.2)
            box(0, side * 38.2, -.04, 122, 1.9, .06, path)
        for j in range(46):
            person(random.gauss(0, 22), random.choice([1, 1, -1]) * random.uniform(36.9, 38.9), 0)
        dugout(-7, -37.3, 4.4)
        dugout(7, -37.3, 4.4)
        for x in (-30, 26, 33):
            box(x, -37.5, .45, 2.6, .5, .12, path)
        # The corner of the club house with its terrace
        box(-56.5, 38.4, 1.6, 11, 5, 3.2, red if not snow else white)
        box(-49.2, 38.4, .5, 1.6, 1.6, .1, amber)
        box(-46.6, 38.7, .5, 1.6, 1.6, .1, teal)
        for t in (-1, 1):
            box(58.5, 20 * t, .6, 1.9, 4.2, 1.3, random.choice([red, blue, steel]))
    elif stage == 1:
        rail(-36.2)
        ads([1], False, False)
        stand(1, 3, 30, .42, .2, stone)
        box(0, -38.2, -.04, 122, 1.9, .06, path)
        for j in range(70):
            x = random.gauss(0, 24)
            if 2.5 < abs(x) < 12:
                continue
            person(x, random.uniform(-38.9, -36.9), 0)
        dugout(-8, -37.6, 6)
        dugout(8, -37.6, 6)
        for side in [-1, 1]:
            for t in [-1, 1]:
                mast(54 * side, 35.3 * t, 0)
    elif stage == 2:
        ads([-1, 1], True, False)
        for side in [-1, 1]:
            stand(side, 4, 46, .55, .24, teal if side > 0 else stone)
            stand(side, 4, 20, .4, .22, stone, "x", 57.4)
            for t in [-1, 1]:
                mast(55.6 * side, 35.6 * t, 0)
        dugout(-8, -36.9, 8)
        dugout(8, -36.9, 8)
    elif stage == 3:
        ads([-1, 1], True, True)
        for side in [-1, 1]:
            stand(side, 5, 57, .8, .34, teal if side > 0 else blue)
            stand(side, 6, 33, .78, .34, blue, "x", 57.3)
            for t in [-1, 1]:
                mast(57.5 * side, 37 * t, 1)
        dugout(-9, -37.1, 10)
        dugout(9, -37.1, 10)
    else:
        ads([-1, 1], True, True)
        for side in [-1, 1]:
            stand(side, 6, 62, .97, .55, teal if side > 0 else blue, first=37.1)
            stand(side, 7, 36, .97, .55, teal, "x", 57.)
            # The roof begins at the edge of the picture.
            box(0, side * 40.6, 13, 130, 1.5, .3, steel)
            for j in range(40):
                box((j - 19.5) * 3.2, side * 39.9, 12.9, .12, 1.6, .16, white)
            box(side * 62, 0, 13, 1.6, 84, .3, steel)
        dugout(-10, -36.95, 12)
        dugout(10, -36.95, 12)
        for side in [-1, 1]:
            for j in range(18):
                box((j - 8.5) * 6.6, side * 39.8, 13.3, 1.6, .5, .3, board[2] if night else white)

    # Trees around the smaller grounds
    tones = {
        "autumn": [(.30, .13, .02), (.42, .20, .03), (.22, .10, .03), (.14, .16, .04)],
        "snow": [(.66, .72, .80), (.78, .83, .90), (.30, .36, .36), (.55, .61, .66)],
    }.get(light, [(.024, .12, .044), (.07, .22, .043), (.12, .28, .063), (.025, .16, .085)])
    leaves = [mat("Baum", c) for c in tones]
    count = [64, 48, 26, 0, 0][stage]
    for j in range(count):
        side = random.choice([-1, 1])
        x, y = side * random.uniform(59.5, 63), random.uniform(-42, 42)
        if j % 3 == 0:
            x, y = random.uniform(-58, 58), side * random.uniform(40.2, 42.5)
        if stage == 0 and x < -42 and y > 33:
            continue
        b.ops.mesh.primitive_ico_sphere_add(
            subdivisions=2, radius=random.uniform(1.5, 3.1),
            location=(x, y, random.uniform(2, 6)))
        b.context.object.data.materials.append(random.choice(leaves))
    if light == "autumn" and stage < 3:
        for _ in range(900):
            x, y = random.uniform(-61, 61), random.uniform(-40, 40)
            if abs(x) < 53 and abs(y) < 34.6:
                continue
            s = random.uniform(.14, .34)
            box(x, y, .03, s, s, .02, random.choice(leaves))
    if snow:
        # Cleared snow lies in low heaps beside the pitch.
        heap = mat("Schnee", (.86, .90, .96))
        for _ in range(150):
            side = random.choice([-1, 1])
            x, y = random.uniform(-54, 54), side * random.uniform(34.9, 35.5)
            if random.random() < .3:
                x, y = side * random.uniform(54.6, 55.5), random.uniform(-34, 34)
            box(x, y, .1, random.uniform(.8, 3), random.uniform(.3, .6), random.uniform(.15, .4), heap)

    for m, (v, f) in groups.items():
        mesh = b.data.meshes.new(m.name)
        mesh.from_pydata(v, [], f)
        mesh.materials.append(m)
        sc.collection.objects.link(b.data.objects.new(m.name, mesh))

    if night:
        for side in [-1, 1]:
            for t in [-1, 1]:
                b.ops.object.light_add(type="SPOT", location=(60 * side, 42 * t, 34))
                o = b.context.object
                o.data.energy = 95000 if stage else 60000
                o.data.spot_size = 2.1
                o.data.spot_blend = .9
                o.data.shadow_soft_size = 1.4
                o.data.color = (.93, .97, 1.)
                dx, dy = -42 * side, -24 * t
                o.rotation_euler = (math.atan2(math.hypot(dx, dy), 34), 0,
                                    math.atan2(dy, dx) - pi / 2)
                o.rotation_euler[0] = math.atan2(math.hypot(dx, dy), 34)
    else:
        angle, strength, color = {
            "summer": ((.52, -.43, 0), 2.45, (1, 1, 1)),
            "autumn": ((.78, -.62, 0), 2.5, (1, .86, .66)),
            "snow": ((.70, -.55, 0), 1.5, (.92, .95, 1)),
        }[light]
        b.ops.object.light_add(type="SUN", rotation=angle)
        sun = b.context.object.data
        sun.energy, sun.angle, sun.color = strength, .08, color
    b.ops.object.camera_add(location=(0, 0, 110))
    sc.camera = b.context.object
    sc.camera.data.type = "ORTHO"
    sc.camera.data.ortho_scale = 122
    sc.camera.data.clip_end = 200
    sc.render.image_settings.file_format = "JPEG"
    sc.render.image_settings.color_mode = "RGB"
    sc.render.image_settings.quality = 88
    sc.render.filepath = os.path.abspath(f"assets/stadium/{stage}-{light}.jpg")
    b.ops.render.render(write_still=True)


for stage in stages:
    for light in lights:
        plate(stage, light)
