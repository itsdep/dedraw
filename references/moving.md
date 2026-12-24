# Walking, running, jumping, pushing

For heroes of the engine (`people.md`). Read it only if somebody in the film gets from one place to another.

```rust
let way = x / (0.8 * 1.2f32.sin());                      // how far they have come: x / (size * yaw.sin())
let q = Pose::walk(p(x, 980.0), 0.8, 1.2, way);          // point between the feet, size, turn, way
let q = Pose::run(p(x, 980.0), 0.8, 1.2, way);
```

**Feet never slide** if the last number of `walk` and `run` is the way along the line they walk on: `x / (size * yaw.sin())`. Keep the yaw in this formula the same for the whole walk, also when the pose turns. `x` is measured on the ground under the feet: if the camera goes along and the ground passes at 200 pixels a second, `x` is the place on the screen plus `200.0 * t`. A stroll is about 500 x size pixels a second, a run 1500 x size. With `walk` a foot comes down whenever `way` passes a whole number of 265: put the sound of the step there. One step is 265 x size when walking and 575 x size when running: choose the speed so that a step falls on a beat. With other legs everything is multiplied by `tall`: `way = x / (size * yaw.sin() * tall)`. Those with short legs take more steps: in `parade.rs` two on a beat, the others one.

**Nobody starts at full speed.** Out of a stand use `Pose::dash(ground, size, yaw, way)`, `way` from the place where the person stood: low short steps far forward, then longer ones, after a second it is `run`. The way has to grow like this: `let s = t - start; let x = speed * (s - slow * (1.0 - (-s / slow).exp()));` with `slow` 0.3 for somebody light and quick, 0.6 for somebody heavy. Before it, 0.2 s down and back with bent knees. `Pose::steps(way)` passes a whole number whenever a foot comes down: put sounds and dust there. Somebody who runs in from outside the picture is at full speed already: `run`.

- **From standing to walking:** blend with `q.to(&walk, u)` over 0.3-0.5 s and let the speed grow at the same time; `overlay.rs` has it complete.
- **Turning on the spot** drags both feet over the ground. Let them hop: knees down, up, turn in the air, land with bent knees. Or two small steps.
- **A jump**: 0.2 s down with bent knees, then `at[1]` flies along `4 u (1 - u) * height`, legs pulled up at the top, landing on bent knees that give way for 0.15 s. Hair and coat come after by themselves.
- **A push** goes from body to body: one falls against the next within 0.2 s, leans on them while they go over too, then swings back. If each is upright again before the next one moves, it is a wave in a stadium.
- **What follows from a blow comes after it**: first the body tips, two frames later the hat flies.
- **Several people** never do the same at the same moment: other step lengths, other phases (`way + 90.0`), one turns 0.2 s after the other. In step they are a parade.
- If you change `legs`, put the feet back on the ground: `q.at[1] = ground - who.reach(&q) * q.size`.

## Nothing jerks, nothing pops

`cargo run --release -- check` paints every frame and prints what a sheet hides: second, what, where in the frame, and how many times more than what one notices. **Then open `out/check.png`**: the worst ten places, five frames in a row of each, cut out large. Most of the list can be judged from it. After a fix `check 10 12.5` looks at these seconds only.

| It says | Mostly it is | Do |
|---|---|---|
| a jerk, the left hand (elbow, head, foot) | an `if t < x` between two poses, a key that is reached at full speed, a number that turns over (`fract`, `%`, `floor`, a different seed) | let one pose go over into the other: `a.to(&b, smooth(x - 0.1, x + 0.1, t))` |
| a jerk, the picture | something is painted from one frame to the next: `if t > x`, `contains(&t)`, a thing that changes its place in the order | `a.fade(smooth(x - 0.06, x + 0.06, t), \|a\| ...)` around it |
| something shines through while it changes | an arm goes from behind the head or the body to before it in full view, and for five frames it is half transparent | lead the hand round: beside the face, below the chin. A hand with something to do does not pass over the face |

- **Do not hang things on "the lowest point" or "the nearest one".** Another point becomes the lowest, and the scarf jumps. Take the middle of all, weighted by how low they are: `((y - lowest) / 5.0).exp()`.
- **Hips**: with short or long legs they are not at `pose.at`. For sitting down, stairs, vehicles take `who.hips(&q)` and correct `at` by the difference, or he drops through the seat and comes up again.
- **Hopping for joy** is `sin²`, not `abs(sin)`: the second one jerks at every landing.
- **A quick move** is quick for a reason: a hand that comes down on a key needs 0.15 to 0.2 s, that is ten frames. In five it looks like a mistake.
- **A key pose right before a cut** gives one frame of the next scene. End the movement a quarter of a second earlier or let it go on over the cut.
- **A face changes in a blink**: shut the eyes for four frames and open them with the new face. A smile that slides into fright looks like rubber.
- A foot that falls on the ground, rain and letters that are typed may stay in the list. For a flash, a blow, a collapse call `a.meant()` in those frames, then the list is short enough to be read.
