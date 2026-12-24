# The engine

`use dedraw::*;` brings everything. Colours are `"#rrggbb"` or `C = [f32; 3]`, points are `P = [f32; 2]`, y goes down, times are seconds, angles are radians, positive turns clockwise. People have their own pages, `people.md`, `moving.md` and `speech.md`, and so has sound, `sound.md`. Something is not here? `grep -n "pub fn" SKILL/engine/src/*.rs` shows all there is, with a line about each above it.

## Film

```rust
Film { width: 1920, height: 1080, fps: 60, seconds: 12.0, look: look("painted") }.run(
    |t, scale| {                           // paint this moment
        let mut a = Art::new(1920, 1080, scale);
        a.time = t;                        // ink lines live a little instead of standing still
        a.ambient = [0.42, 0.42, 0.5];
        a.lamps = vec![Lamp { at: [1500.0, 100.0, 700.0], color: [1.0, 0.93, 0.8], power: 1.0, reach: 2600.0 }];
        ...
        a.finish(0.4, 0.04, 0.3, (t * 12.0) as i32);
        a
    },
    || None);                              // or a Sound
```

| Command | |
|---|---|
| `frame SECONDS out.png [scale]` | one moment |
| `sheet out.png [count] [from] [to]` | moments side by side, each with its second |
| `sheet out.png at 1.2 3.4 7` | exactly these moments: the key poses, or what a critic named |
| `looks SECONDS out.png` | one moment in all twelve looks |
| `cast out.png` | the heroes from all sides, close up and as black shapes, if `main` names them (`people.md`) |
| `check [from] [to]` | goes through every frame, or those from second to second: joints that jerk, places that pop, heroes who shine through themselves, dead time, a bare edge of the picture, frames that depend on others (`moving.md`). The worst ten places go to `out/check.png`, five frames of each. A part has a picture of its own, `out/check-10.png`, so parts of a long film can be checked at the same time |
| `sound out.wav` | only what one hears, in a second |
| `render out.mp4 [scale] [from] [to]` | the film or a part of it; `.gif`, `.webm`, `.mov` by the name |
| `critic video.mp4 [folder]` | any finished video measured and cut up, see `critic.md` |

With all of them: `--look NAME`, `--fps N`, `--music FILE`, `--over X`, `--at SECONDS`. For films in which somebody speaks (`speech.md`): `--voice FILE`, `--text "WORDS"`.

**A film without a background.** Call `a.track()` right after `Art::new`, paint only the hero and the shadow under the feet, end with `finish` as always. `render hero.mov` (ProRes 4444, for editors) and `hero.webm` (for the web) are see-through. `--over their.mp4 --at 5` lays the hero over the user's video from second 5 on and keeps its sound; a photo or a colour like `#00b140` works too. Light the hero like the footage: same side, same warmth.

**Names of your own.** `use dedraw::*` brings short names: `REST`, `OPEN`, `FIST`, `look`, `play`, `place`, `thing`, `line`, `hash`... A constant or a function of yours with the same name takes its place without a word, and `q.grip = [REST; 2]` means yours. Give your own names a word in front: `BAR_REST`, `cat_look`.

## Numbers in time

| | |
|---|---|
| `seg(t, a, b)` | 0 before `a`, 1 after `b`, soft between |
| `smooth(a, b, x)`, `clamp01(x)` | the same for any number; cut to 0..1 |
| `spring(\|t\| [x(t), y(t)], t, 2.0, 0.4)` | what hangs on something that moves: follows late, swings past, settles. Then how fast (Hz) and how heavy (0.2 rubber, 1 lead) |
| `blink(t, &[1.2, 4.0])` | how far the lids are shut |
| `on(t, 12.0)` | the clock in steps: twelve drawings a second. A style of its own, not the normal case |
| `lerp(a, b, u)`, `mix2(p, q, u)`, `mixc(c, d, u)` | between two numbers, points, colours |
| `hash(i, k, seed)`, `noise(x, y, seed)`, `fbm(x, y, seed)` | 0..1: scatter, smooth noise, noise with detail |

## Shapes

| | |
|---|---|
| `blob(&[p(x, y), ...])` | closed smooth curve through the points. Repeat a point to get a corner there |
| `line(&[...])` | open smooth curve |
| `cut(&[...], wobble, seed)`, `board(x, y, w, h, wobble, seed)` | straight edges, slightly uneven by hand |
| `oval(center, rx, ry)`, `arc(center, rx, ry, from, to)` | |
| `card(x, y, w, h, r)` | a rectangle with round corners |
| `bubble(mid, w, h, tip)`, `burst(mid, r, points, seed)` | only the shape of a speech bubble with its tail at `tip` (a whole one that speaks: `a.says`); a star for a blow, a shout, a price |
| `hull(points)` | the rubber band around a heap of points: two ovals make a cone, a bone, a drop |
| `tube(&line, \|u\| width)` | a line with body: arm, tail, rope, stem, leg. `u` runs 0..1, `width` is the whole width there |
| `limb(&line, \|u\| width, 1.0, 0.2)` | the same with ends of your choice: 1 round, 0 cut straight |
| `sides(&line, \|u\| width)` | only the two edges of a tube, as open lines |
| `s.mv(x, y)`, `s.aff(aff)`, `s.map(\|q\| ...)`, `s.part(a, b)`, `s.at(u)`, `s.bounds()`, `s.center()` | moved, transformed, bent, a piece, a point on it |

## Paint

Coordinates are always those of the scene. For a closer or moving camera call `a.camera(center, zoom)` before painting. A second call replaces the first one, `a.camera(middle, 1.0)` is the whole scene again: for captions that do not come closer. For a camera that goes round something see `space.md`.

```rust
a.lamps = vec![Lamp { at: [x, y, height], color: [1.0, 0.8, 0.5], power: 1.4, reach: 500.0 }];
a.obj(&shape, &Mat::new("#e8604a").round(46.0), 6.0);     // solid, lit, with outline
```

**`Mat`** is what a thing is made of: `Mat::new("#base")`, then
`.round(px)` how far the edge curves away (0 is a flat board, half the width is a ball or a pipe), `.lit("#")`, `.shade("#dark", "#deep")` for own tones, `.rough(0..1)` broken brush borders, `.flow(angle, length, width)` direction and size of brush marks, `.gloss(0..1.5)`, `.glow(0..1)` shines by itself, `.seed(n)`.

| Call | For |
|---|---|
| `a.obj(&s, &m, width)` | a thing with an outline. The look may recolour or drop the outline |
| `a.grow(&body, &way, wide, &m, width)` | an arm, leg, wing, neck or tail that lies on its body and grows out of it, without seam or sausage end. `way` is a `line` from the joint inside `body` to the free end, `wide` its width, `\|u\| lerp(60.0, 40.0, u)`. `body` is painted already, with the same `m` |
| `a.form(&[&s1, &s2], &m, None)` | several shapes as one body without seams: clouds, a crown of leaves, a bent sleeve |
| `a.paint(&s, &m)` / `a.contour(&s, &m, width)` | only the body / only the outline. Several shapes with one outline round all of them: first `contour` for each, then `form` for all |
| `a.bent(&s, &m, width)` | a sharply bent tube, for elbows |
| `a.pen(&line, width, color)` | a drawn line: mouth, whisker, crease. Stays in every look |
| `a.brush(&line, &Brush::new("#", width).a(alpha).dry(0..1).taper(start, end))` | one bristle stroke: hair, wood. A clean highlight on something shiny: `.a(0.8).dry(0.0).taper(0.3, 0.3)`; on rough or dark hair leave it out |
| `a.tone(&s, color, alpha)` | flat colour: pupils, small marks |
| `a.fill(&s, \|q\| (color, alpha))` | colour per point: sky, gradients |
| `a.soft(&s, color, alpha, blur)` | soft edge: cast shadow, blush, haze. It goes over holes in a tracked sheet too, so a shadow on a wall with a window belongs into `a.outside(&window, ...)` |
| `a.glow(center, radius, [r, g, b], strength)` | light in the air |
| `a.clip(&s, \|a\| ...)`, `a.outside(&s, \|a\| ...)` | everything painted there stays within the shape, or out of it |
| `a.with(Aff::at(place, turn, sx, sy), \|a\| ...)` | draw in a moved, turned, scaled frame. `aff.go(q)` is where a point of it is outside, `aff.inv().go(q)` the way back: a hero who dives head first is a standing one in a frame turned by `PI / 2.0` |
| `a.mirror(y, t, \|q\| strength)` | wet ground that reflects what is above `y` |
| `a.fade(k, \|a\| ...)` | everything painted there is only there to the share `k`, as one thing. For what appears, goes or changes from behind to the front: at once it would pop. Let `k` run over 0.1 to 0.2 s |
| `a.air = (color, k)` | the air before what is painted from now on, `k` 0 to 1: things far away become pale. Set it back to 0 before the hero |
| `a.steady(number, \|a\| ...)` | everything inside keeps its lines from frame to frame, whatever was drawn before it: without it one line more or less changes the lines of everything painted after it. A fixed number for each thing that moves, comes or goes, and for each hero |
| `a.defocus(r)`, `a.bloom(from, r, strength)`, `a.finish(relief, paper, corners, seed)` | whole picture. `finish` comes last and always: it prints the look |

## Fire, smoke, a blow, and signs at a head

They run by the time you give them and nothing in them pops. The signs belong into the frame of the head: `a.with(who.on_head(&q), |a| a.sweat(t, 1.0))`, after the figure.

| Call | |
|---|---|
| `a.fire(foot, size, t, seed)` | flames `size` high whose tongues break off. A house on fire: smoke and three or four large ones painted before the house, so that they come up from behind the roof; small ones in the windows, in `a.clip(&window, ...)`; soot above the windows with `a.soft`; `a.glow` on the grass and a warm lamp on everybody near |
| `a.smoke(foot, size, t, "#5a5566", seed)` | a column 2.4 times as high as `size`; light colours are steam |
| `a.dust(at, size, u, "#e8dcc8", seed)` | something heavy lands: `u` from 0 to 1 in 0.6 s |
| `a.bang(at, size, u, "#ffd84c", seed)` | the star of a blow: `u` from 0 to 1 in 0.3 s, in the frame in which it hits |
| `a.speed(from, to, wide, k, seed)` | lines behind somebody who shoots off; `k` falls to 0 in 0.2 s |
| `a.sweat(t, k)`, `a.anger(t, k)`, `a.love(t, k)`, `a.sleep(t, k)` | drops that fly off; the mark at the temple, from `k` 0.7 on steam from the ears; hearts; Z Z Z |
| `a.dizzy(t, k, behind)` | stars round the head: once with `true` before the figure, once with `false` after it |

| `a.dye(&s, base, \|a\| ...)` | what you paint in it colours a cloth, a wall, a shell of the colour `base` that is painted already: light, folds and shadows stay. For the clothes of a person take `pattern`, `people.md` |
| `a.says(&font, "Done! ✅", mid, tip, size, u, left)` | somebody says something: a bubble round `mid` that grows out of the speaker and fits its words. `tip` is near the mouth, not on the face; `u` the seconds since it came, `left` until it goes; `\n` begins a line. `"..."` thinks with three dots that hop, `✅` and `❌` at the end pop in as a button. Paint it after everything, only `finish` comes later |
| `a.meant()` | this frame jumps on purpose (a flash, a blow, a collapse): `check` leaves out what jerks right here, so that the real faults are not lost among them. Never for a hand or a head |

One sign at a time, and only where the face has already said it: signs make a joke louder, they do not make one.

## Sets and the camera

Paint what stands still once, on a sheet of its own, and lay it under every frame. The sheet may be wider than the frame:

```rust
static STREET: OnceLock<Art> = OnceLock::new();
let far = STREET.get_or_init(|| {
    let mut s = Art::new(4000, 1080, scale);
    (s.ambient, s.lamps) = (a.ambient, vec![sun()]);     // a sun far away lights the whole sheet alike
    street(&mut s);
    s
});
a.lay_at(far, |q| p(q[0] + cam * 0.6, q[1]));            // what of the sheet shows at the point q of the scene
```

- `q` is in the scene, `a.camera` is already counted: for a set as large as the scene `|q| q` is all it takes.
- **Depth** comes from several sheets with their own factor: sky 0.05, hills 0.2, houses 0.6, pavement 1. Near sheets need `s.track()` first, then only what is painted on them covers what is behind; `a.lay_at(&trees, \|q\| q)` after the people puts trees in front of them.
- **Wind in the leaves**: add a little noise that depends on `t` to `q`, more at the top than at the roots.
- **An endless street**: `(q[0] + cam).rem_euclid(4000.0)`, with a sheet whose ends fit together.
- **A zoom** of a painted set gets soft above 1.3 times. For a closer shot paint a second sheet with `s.camera(center, zoom)`.
- A sheet is as large as its film: use `OnceLock`, never paint it inside a frame.

**A film that changes its look on the way**: `Art::styled(look("neon"), 1920, 1080, scale)` is a sheet in a look of its own. Keep one painted set for every look. For a change that runs over the picture paint both and take `px` from the one or the other; `examples/talk.rs` does it on a spoken word.

## A film with cuts

Set `a.shot = (from, to);` at the beginning of every shot, the seconds between its two cuts. Hair, scarves and turning hands look a little back and ahead in `act`: without it they see the pose on the other side of the cut, and for a few frames both shine through each other. For something of your own that looks back, `spring` for example, clamp the time yourself.

## A loop

The last picture has to lead into the first. Three things do it:

- What travels, travels a whole number of times: the wood repeats after sixteen steps, snow falls through its box once or twice, a wave turns `2.0 * PI * n * t / LOOP`.
- `a.around = LOOP;` next to `a.time = t;`. Then the people of the engine blink, sway and breathe so that it fits at the seam. The same for your own small things: `let s = a.life(t);` runs forwards for one half and back for the other.
- `Sound::around(LOOP)`, a whole number of bars.

`critic` says how large the step at the seam is, and shows it in `loop.png`.

## Drawings in time

```rust
type Drawing = Vec<Vec<P>>;        // a pose: its lines by number
let reel = Reel { keys: &poses(), plan: &[(0.0, 0, 0.1), (1.2, 2, 0.2)] };
//                                         second, drawing, how long the change takes
let mut d = reel.loose(t, |line| [0.0, 0.05, 0.05, 0.12][line]);   // seconds every line comes behind the body
d[3] = reel.tail(t, 3, 0.03);      // a tail or a ribbon: every point later than the one before, so it whips
redraw(&mut d, t, 0.8);            // the line of a new drawing never lies exactly on the last; leave out lines that hold numbers: &mut d[..14]
```

All poses of a character have the same lines with the same number of points in the same order. Between poses the points travel in arcs, go a little too far and settle. Change over in 0.15-0.35 s. If two poses are too different to morph (front to back), put one between them or cut on a fast move. `reel.at(t)` moves all lines at once: right for things, stiff for living beings.

## Words

```rust
let f = Font::find("sans bold");                          // or "Georgia", or Font::open("own.ttf")?
let text = f.wrap("Why do leaves turn yellow?", 84.0, 860.0);
a.words(&f, &text, p(540.0, 200.0), 84.0, hex("#33202c"));   // plain, centred
for l in f.letters("Hello", at, 200.0) { a.letter(&l, &mat, 7.0); }   // solid letters
a.with(Aff::at(l.at, turn, k, k), |a| a.glyph(&l, &mat, 7.0));        // one letter that moves
```

`f.width(text, size)` is how wide a line gets: a board, a frame or a speech bubble is made to fit it. Of a letter `l` you get `at` (where it stands), `wide`, `sign`, and its shapes around its own middle: `body` to paint, `lines` to outline.

`at` is the baseline: the middle of capital letters lies `0.36 * size` above it, so a word stands in the middle of a board or a bubble at `middle + 0.36 * size`.

`Font::find` takes the nearest font of the computer. If it is not the one you asked for, it says so in the terminal: then the font is missing or an `.otf`, which cannot be read; only `.ttf` and `.ttc` can.

Signs that the font lacks (emoji, Chinese) come from another font of the computer in the same colour, or are left out with a warning. Letters are not joined and run left to right, so Arabic, Hebrew and Indic scripts come out wrong. Keep the font in a `OnceLock`.

## Speed

A frame costs mostly what covers many pixels. Paint the set once per shot, keep `soft` and `glow` small in number, draft at scale 0.5. Never create a `Font` or a set inside every frame. A Full HD second at 60 fps takes 3 to 7 seconds on 12 threads.
