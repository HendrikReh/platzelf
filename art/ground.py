"""Rebuild the orthographic stadium plate from the project root using Blender -b -P."""
import bpy as b, math, random, os
from math import sin, cos, pi
random.seed(32)
b.ops.wm.read_factory_settings(use_empty=True)
sc = b.context.scene
sc.render.engine='CYCLES'
sc.cycles.samples=6
sc.cycles.max_bounces=2
sc.cycles.use_denoising=False
sc.render.resolution_x,sc.render.resolution_y=2440,1600
sc.render.resolution_percentage=100
sc.view_settings.view_transform='Standard'
sc.world=b.data.worlds.new('Overcast')
sc.world.color=(.38,.47,.54)
def mat(name,c):
    m=b.data.materials.new(name)
    m.diffuse_color=(*c,1)
    m.use_nodes=True
    m.node_tree.nodes.get("Principled BSDF").inputs["Base Color"].default_value=(*c,1)
    return m
grass=[]
for k in (1,.82):
    m=mat('Rasen',(.05,.4,.1))
    m.use_nodes=True
    n=m.node_tree.nodes
    noise=n.new('ShaderNodeTexNoise')
    noise.inputs['Scale'].default_value=480
    noise.inputs['Detail'].default_value=3
    ramp=n.new('ShaderNodeValToRGB')
    for el,v in zip(ramp.color_ramp.elements,(.45,1.55)):
        el.color=(.048*k*v,.32*k*v,.118*k*v,1)
    m.node_tree.links.new(noise.outputs['Fac'],ramp.inputs[0])
    m.node_tree.links.new(ramp.outputs[0],n.get('Principled BSDF').inputs['Base Color'])
    grass.append(m)
white,stone,dark,steel,teal,amber,skin,red=[mat(str(i),c) for i,c in enumerate([
 (.92,.94,.85),(.22,.26,.26),(.018,.035,.048),(.42,.51,.55),(.018,.32,.3),(.94,.45,.05),(.58,.34,.19),(.7,.08,.04)])]
# Batch the thousands of boxes by material.
groups={}
def box(x,y,z,w,h,d,m):
    v,f=groups.setdefault(m,([],[]))
    i=len(v)
    v.extend((x+a*w/2,y+c*h/2,z+e*d/2) for e in (-1,1) for a,c in [(-1,-1),(1,-1),(1,1),(-1,1)])
    f.extend(tuple(i+j for j in face) for face in [(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)])
box(0,0,-.15,140,100,.2,stone)
box(0,0,-.065,113,74,.1,grass[1])
for i in range(16):box((i-7.5)*105/16,0,-.05,105/16,71,.1,grass[i%2])
def line(x,y,w,h):box(x,y,.012,w,h,.014,white)
def arc(x,y,r,start=0,end=2*pi):
    curve=b.data.curves.new('Kreide','CURVE')
    curve.dimensions='3D'
    curve.bevel_depth=.082
    s=curve.splines.new('POLY')
    s.points.add(100)
    for i,p in enumerate(s.points):
        a=start+(end-start)*i/100
        p.co=(x+r*cos(a),y+r*sin(a),.024,1)
    o=b.data.objects.new('Bogen',curve)
    sc.collection.objects.link(o)
    o.data.materials.append(white)
arc(0,0,9.15)
line(0,0,.17,68)
line(0,0,.44,.44)
for side in [-1,1]:
    line(0,side*34,105,.17)
    line(52.5*side,0,.17,68)
    line(41.5*side,0,.36,.36)
    a=pi if side==1 else 0
    arc(side*41.5,0,9.15,a-.926,a+.926)
    for depth,width in [(16.5,40.32),(5.5,18.32)]:
        line((52.5-depth)*side,0,.17,width)
        for t in [-1,1]:line((52.5-depth/2)*side,t*width/2,depth,.17)
    for i in range(7):box(side*(52.5+i*.33),0,2.38-i*.11,.045,7.36,.045,white)
    for i in range(23):box(53.5*side,(i-11)*.333,2.34,2,.038,.045,white)
    box(52.5*side,0,2.46,.21,7.52,.21,white)
    for t in [-1,1]:
        box(side*53.5,t*3.66,2.4,2,.15,.15,white)
        box(side*52.5,t*3.66,1.22,.19,.19,2.44,white)
        a=math.atan2(-t,-side)
        arc(52.5*side,34*t,1,a-pi/4,a+pi/4)
        box(52.5*side,34*t,.8,.07,.07,1.6,white)
        box(52.5*side+.24,34*t,1.6,.6,.35,.08,amber)
    # Rails, advertising boards, turnstiles, concrete terraces
    for j in range(33):
        x=(j-16)*3.45
        box(x,side*36.5,.58,3.41,.25,1.16,random.choice([white,teal,steel,dark]))
        box(x,side*36.5,1.18,3.43,.09,.08,steel)
    box(side*56.4,0,.62,.15,72,1.24,dark)
    for y in range(-36,37,2):box(56.4*side,y,1,.24,.18,2,steel)
    for j in range(5):box(0,side*(37.6+j*.88),j*.22-.1,70,.86,.27,stone)
    for j in range(280):
        x=random.uniform(-34,34)
        row=random.randrange(4)
        if abs(x)%9<.8 or (side==-1 and 3<abs(x)<14):continue
        y=side*(37.6+.88*row)
        z=row*.22
        box(x,y,z+.9,.52,.33,1.32,random.choice([teal,teal,white,dark,dark,steel,amber,red]))
        box(x,y,z+1.6,.28,.29,.33,random.choice([dark,skin,skin,stone]))
    box(side*8,-37.9,1.96,9,1.55,.14,teal)
    for i in range(15):box(side*8+(i-7)*.6,-37.9,2.06,.04,1.55,.07,steel)
    for t in [-1,1]:
        x,y=54*side,32*t
        box(x,y,6,.24,.24,12,steel)
        box(x,y,12,1.2,2.9,.45,dark)
        for i in range(5):box(x,y+(i-2)*.55,12.28,.97,.45,.15,steel)
leaves=[mat('Baum',c) for c in [(.024,.12,.044),(.07,.22,.043),(.12,.28,.063),(.025,.16,.085)]]
for side in [-1,1]:
    for j in range(48):
        x,y=side*random.uniform(59,63),random.uniform(-42,42)
        if j>31:x,y=random.choice([-1,1])*random.uniform(36,58),side*random.uniform(39,42)
        b.ops.mesh.primitive_ico_sphere_add(subdivisions=2,radius=random.uniform(1.7,3.4),location=(x,y,random.uniform(2,6)))
        b.context.object.data.materials.append(random.choice(leaves))
for m,(v,f) in groups.items():
    mesh=b.data.meshes.new(m.name)
    mesh.from_pydata(v,[],f)
    mesh.materials.append(m)
    sc.collection.objects.link(b.data.objects.new(m.name,mesh))
b.ops.object.light_add(type='SUN',rotation=(.52,-.43,0))
sun=b.context.object.data
sun.energy=2.45
sun.angle=.08
b.ops.object.camera_add(location=(0,0,110))
sc.camera=b.context.object
sc.camera.data.type='ORTHO'
sc.camera.data.ortho_scale=122
sc.camera.data.clip_end=200
sc.render.filepath='//../assets/ground.png'
sc.render.use_stamp_filename=False
b.context.preferences.filepaths.save_version=0
b.ops.wm.save_as_mainfile(filepath=os.path.abspath('art/Heidepark.blend'), relative_remap=False)
b.ops.render.render(write_still=True)
