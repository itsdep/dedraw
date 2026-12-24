# A camera that goes round

A film is flat until the camera walks round somebody: trees pass before him, behind him the wall becomes a valley, one sees his face and then his back. The people of the engine can be seen from every side, so this costs little: they and a dozen painted things stand in a room of three dimensions, and an `Eye` says where each is in the frame.

`engine/examples/orbit.rs` is a whole film made this way, 330 lines: begin with a copy of its parts.

Use it when the request says fly round, orbit, 3D, drone, "camera spins", when a place deserves to be seen, or for one move that leads into something: a window, a phone, an eye. Not in every film. One such move of 5 to 10 s is an event, three are a fairground.

## Room and eye

A place is `V = [x, y, z]`: x to the right, **y up**, z towards the one who stands in front. The measure is that of the people: a figure of size 1 is 1100 high.

```rust
let hero = [way(t), 0.0, 0.0];
let turn = lerp(0.3, 3.3, smooth(0.0, 9.0, t));                      // 0 from the front (+z), PI/2 from the right (+x), PI from behind
let eye = Eye::round([hero[0], 560.0, 0.0], 1500.0, turn, 90.0, 1400.0, p(960.0, 560.0));
//                    what it looks at      how far      how much higher, lens, where in the frame that comes
let (feet, k) = eye.see(hero).unwrap();                              // its place in the frame and how large things are there
let pose = Pose::walk(p(0.0, 0.0), k, eye.yaw(PI / 2.0), way(t) / who.tall);    // he goes along +x, whatever side we see
```

| | |
|---|---|
| `Eye::round(it, far, turn, high, zoom, mid)` | circles round `it`; let `turn` grow |
| `Eye::look(from, it, zoom, mid)` | stands at `from`: for a flight between places, blend `from` and `it` |
| `eye.see(q)` | `Some((place, k))`: where `q` is, and how many pixels one unit has there. `None` behind the eye |
| `eye.depth(q)` | how far in front: sort by it, far things first |
| `eye.yaw(heading)` | `yaw` for a pose that looks along `heading` (0 is +z, PI/2 is +x) |
| `eye.goes_on(pose, &later)` | the pose of another moment as the camera of now sees it, for the function you give to `draw`: `\|s\| eye.goes_on(walk(s, &eye), &eye_at(s))`. The camera turns him, but his hair does not fly from it |
| `eye.plane(q, o, u, v)` | which point of a flat thing (corner `o`, sides `u` and `v`) shows at the point `q` of the frame, as shares 0..1: for grounds, walls, screens, with `a.lay_at` |
| `eye.ray(q)` | the direction in which a point of the frame lies |

`zoom` 1400 is a usual lens at 1920 wide. The eye never tilts: upright things stay upright. To look down on something raise `high`; the horizon goes up in the frame.

**The speed of the camera** is what one feels. Keep places for it in a list (turn, distance, height, where he is in the frame) and go through them with a curve that does not stop at each. Slow while there is something to look at, fast in between. The best moment is what comes into view, so give it a beat of the music.

## What stands in it

Paint each thing once and put it up as often as you like:

```rust
let tree = Stamp::new(&a, 700.0, 1300.0, 1.1 * scale, |a| spruce(a));      // a sheet of its own; keep it in a OnceLock
let (q, k) = eye.see([x, ground(x, z), z])?;
a.stamp(&tree, Aff::at(q, 0.0, k * 2.0, k * 2.0).mul(Aff::at(p(-350.0, -1280.0), 0.0, 1.0, 1.0)), (haze, thick), blur);
//              the point (350, 1280) of the sheet, its root, stands at q; one of its units is 2 in the room
```

`haze` is the colour of the air and `thick` how much of it lies before the thing: `0.85 * (1.0 - (-depth / 5000.0).exp())`. This is half of the depth, do not leave it out. `blur` 1 to 2 for what is nearer than the hero. Three or four drawings of trees, three of stones, a few tufts of grass are a wood of five hundred: scatter them with `hash`, in groups with glades, never in a row.

**Order in a frame:** sky and distance, ground, things behind the hero from far to near, hero, things before him. While the camera turns, two trees change their order, and that pops. `a.far_to_near(list, 45.0, |a, thing| ...)` sorts and lets one go over into the other; the list has for each thing its depth, where it paints (`tree.bounds(at)`) and what your closure needs.

**The distance** is a round picture: a wide sheet, its `x` is the direction, painted so that both ends fit together (noise on a circle: `noise(c * r, s * r, seed)` with `(s, c) = angle.sin_cos()`):

```rust
a.lay_at(&round, |q| { let r = eye.ray(q); p(r[0].atan2(r[2]).rem_euclid(2.0 * PI) * 1400.0 + 2.0, 1000.0 - 1400.0 * r[1] / r[0].hypot(r[2])) });
```

The 2 and a sheet 8 wider than one round are for its outermost points: they are half see-through and would show as a line in the sky.

**The ground** is a sheet painted from above, with the path, the shadows of the trees and patches of colour on it: `a.lay_at(&ground, |q| eye.plane(q, corner, long_side, wide_side).map_or(p(-9e5, -9e5), |e| p(e[0] * LONG, e[1] * WIDE)))`. A third of the usual resolution is enough. A hill is the same with a corner that lies lower: then turn the hero in the frame by the slope one sees, `-(rise * eye.turn.cos()).atan()`, and add the rise to his `lean`.

**Light** stays in the room, so it moves in the frame. A sun in the direction `[sx, sy, sz]` is on the right by `sx * turn.cos() - sz * turn.sin()` and before him by `sx * turn.sin() + sz * turn.cos()`. When that is below 0 he stands against the light: weak lamp, and two low ones left and right that draw his edges.

**Small things in the air**, needles, snow, dust, are what makes one feel the turn. Two hundred points in a box round the eye, `rem_euclid` brings them back.

## Flat things: a screen, a book, a sign

`eye.see` of the corners gives a shape to paint, and a picture gets onto it in true perspective:

```rust
let own = terminal(t);                                                   // an Art of its own, 1600 x 1000
a.clip(&cut(&corners, 0.0, 1), |a| a.lay_at(&own, |q| eye.plane(q, o, u, v).map_or(q, |e| p(e[0] * 1600.0, e[1] * 1000.0))));
```

**Into the screen:** let `eye` fly to a place straight before it, look at the screen all the way, pass beside the shoulder and not through the head, and stop drawing the hero when he is nearer than 130. In the last 0.3 s blend the point from `plane` with the plain one (`mix2(e, whole, u)`), then paint the picture of the screen as the scene itself.

## Mistakes

| You see | Do |
|---|---|
| Something stands before the hero for seconds | go through the whole move once, count for each thing how long it covers him, leave out what does it for more than 0.4 s. A tree that passes by quickly is good |
| What he holds lies on his back when one sees him from behind | paint it before him while the hand is on the far side: `draw`, and `draw_holding` only when it is on ours |
| Hands miss what they hold | bring them there with `touch` to `eye.see(place)`, not with angles |
| Hair and clothes stand off while the camera turns, or a bag, an ear, an arm pops from behind to the front | `eye.goes_on` in the function you give to `draw` |
| He slides over the ground | `way` is the way in the room divided by `tall`, without `size` and `yaw` |
| Trees and stones look stuck on | let their foot end in grass or snow that is painted on the same sheet, and give each its shadow on the ground |
| Cardboard | haze, blur in front, light that goes round, more things near the path |
