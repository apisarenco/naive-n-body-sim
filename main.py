import itertools
import math
import time
import pyglet
import pyglet.gl as gl
from random import random
import nbody_sim


window = pyglet.window.Window(1400, 800)


def make_circle_fill():
    """ Adds a vertex list of circle polygon to batch and returns it. """
    num_points = 40
    rad = math.pi * 2 / num_points # getting 360 / n in radians
    index = list(itertools.chain.from_iterable( (0, x-1, x)  for x in range(2, num_points+1) ))
    index += [0, 1, num_points] # end of fan
    vertices = [0, 0] # adding center of fan
    for i in range(1, num_points + 1):
        angle = rad * i
        vertices += [math.cos(angle), math.sin(angle)]
    vertices += [1, 0] # adding end of fan
    circle = pyglet.graphics.vertex_list_indexed(num_points+2, index, ('v2f', vertices))
    return circle


# Initialize stuff
circlefill = make_circle_fill()

total_objects = 1000

masses = []
px = []
py = []
vx = []
vy = []
for i in range(total_objects):
    mass = random() * 100
    masses.append(mass)
    px.append(random() * 1400)
    py.append(random() * 800)
    vx.append((random() - 0.5) * 4)
    vy.append((random() - 0.5) * 4)

sim = nbody_sim.Simulation(masses, px, py, vx, vy)
step_time = 0.0


def timer(dt):
    global step_time
    start = time.perf_counter()
    sim.step(dt)
    step_time = time.perf_counter() - start


@window.event
def on_draw():
    gl.glClear(gl.GL_COLOR_BUFFER_BIT)
    
    total_objects = sim.total_objects
    px = sim.px
    py = sim.py
    radii = sim.radii
    
    potential_fps = 1.0 / step_time if step_time > 0 else 0.0
    print(f"Objects: {total_objects} | Potential FPS: {potential_fps:.0f}")
    for i in range(total_objects):
        gl.glPushMatrix()
        gl.glColor3f(1, 1, 0)
        gl.glTranslatef(px[i], py[i], 0)
        gl.glScalef(radii[i], radii[i], 1)
        circlefill.draw(gl.GL_TRIANGLES)
        gl.glPopMatrix()


# Schedule an update every 1/300th of a second. After each update, on_draw() is called automatically
pyglet.clock.schedule_interval(timer, 1/300.0)
pyglet.app.run()

