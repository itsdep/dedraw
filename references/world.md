# Places and things

Twelve places and a hundred things come ready: a hero steps into mountains, a street or a living room in five lines, and the camera may go all the way round. They are a first draft that you change, not the picture itself. Whatever the film is about you still draw yourself or change until nobody takes it for a stock drawing.

```bash
cd SKILL/engine
cargo run --release -- places out.png mountains street --hour sunset --season autumn --weather rain --turn 0.6 --seed 3 --look clay
cargo run --release -- things out.png home work "hot air balloon" --turn 0.6 --above 0.25     # groups or names; nothing is all of them
```

Look at the places and things you want on such a sheet before you write the film.

## A place

```rust
static WORLD: OnceLock<World> = OnceLock::new();

|t, scale| {
    let world = WORLD.get_or_init(|| place("mountains").hour("sunset").season("autumn").seed(4).build(W, H, scale));
    let mut a = Art::new(W as usize, H as usize, scale);
    a.time = t;                                                         // clouds, water, grass and cars move by it
    let who = anna();
    let way = |t: f32| 330.0 * t;                                       // how far they have walked, 0 at the start
    let eye = world.eye(way(t), 0.9 * (t * 0.3).sin());                 // looks at somebody at (x, 0, 0) from this angle: 0 from the front, PI/2 from the right
    let (feet, k) = eye.see([way(t), 0.0, 0.0]).unwrap();
    world.show(&mut a, &eye, &mut [([way(t), 0.0, 0.0], &mut |a: &mut Art| {
        who.draw(a, t, |s| Pose::walk(feet, k, eye.yaw(PI / 2.0), way(s) / who.tall))
    })]);
    a.finish(0.5, 0.045, 0.35, (t * 12.0) as i32);
    a
}
```

`show` lights the sheet, paints sky, ground and things from far to near, each hero between what is behind and what is before them, and the weather. Give several heroes as several pairs. Painting costs 0.3 to 1 s a frame and core at 1920 wide, the first frame 2 s more.

| | |
|---|---|
| names | `meadow`, `forest`, `mountains`, `beach`, `desert`, `street` (houses), `city` (shops, towers), `room`, `office`, `space` (no ground: float), `moon`, `underwater` |
| `.hour` | `morning`, `day`, `sunset`, `night`: sky, light, lamps, windows |
| `.season` | `spring` (blossom), `summer`, `autumn`, `winter` (snow on ground, trees and roofs) |
| `.weather` | `clear`, `rain`, `snow`, `leaves`, `bubbles` |
| `.seed` | other trees, other houses, other wallpaper. Never leave it at 1: it is what everybody gets |
| `.look` | another look than the film has, for a film that goes from one into the other; paint on `Art::styled(look, ...)` |
| `world.eye(x, turn)` | a camera that fits. For one of your own see `space.md`: any `Eye` works, 150 to 700 high |
| `world.add(solid, at, size, heading)` | one more thing in it, before the first `show`. Then `world.lit(1.0)` makes it a lamp, `world.drive(700.0)` lets it move along x |
| `world.span` | outdoors a place goes on for ever along x and repeats after `span` = 14400. What you add stands there again too |

**Where things are.** The hero walks along x at z = 0, on the path or the pavement. Room: 2400 to each side, back wall at -1500. Office: 3200, -1700. Trees and houses stand behind z = -700, small things also in front. The road of the street lies between z = -1800 and -450: what drives keeps all its wheels inside, a car at a size of 0.6 with its middle at -820 or -1450. Put what the story needs between z = -600 and 300.

**A place becomes yours** by what only this story has: the stand of the grandfather in the street, a tent in the mountains, the wrong picture on the wall. One such thing in the middle of the frame does more than another season. Two places in one film differ in hour or season as well, else they look like one.

## A thing

`thing(name)` gives a `Solid`: a body one can see from every side.

```rust
let mug = thing("mug").color("#4a7a9c").state(0.8).make();              // build it once, in a OnceLock
a.stand(&mug, p(960.0, 800.0), 2.0, 0.6, 0.25);                         // in a flat scene: foot, size, turn, how steeply one looks down
a.stand_in(&mug, &eye, [300.0, 0.0, -200.0], 1.0, 0.4);                 // in a room with a camera: place, size, heading
```

| | |
|---|---|
| `.color(c)`, `.second(c)` | the largest part, and what is set against it: a roof, a cushion, a ribbon |
| `.seed(n)` | another one of its kind |
| `.state(0..1)` | how far it is open, full, lit or done, see below. 1 if you say nothing, a door 0 |
| `.snow(0..1)` | trees, bushes, stones, houses |
| `.text(s)` | words on it: shop, sign, book, paper, board, box, bag, bottle, coffee, laptop, monitor, phone, tv, bus, truck, trophy, coin, money, calendar |

| Group | |
|---|---|
| nature | tree, birch, spruce, palm, bare tree, bush, grass, flower, mushroom, stone, stump, cactus, fish, cloud, sun, moon |
| home | table, chair, sofa, bed, bookshelf, lamp, tv, plant, window, door, picture, clock, fridge, rug |
| work | laptop, monitor, keyboard, phone, book, paper, board, box, light bulb, camera, microphone, headphones |
| sport | barbell, dumbbell, ball, whistle, gamepad |
| food | mug, glass, bottle, coffee, bowl, apple, pizza, burger, cake, ice cream, donut |
| street | house, tower, shop, street lamp, bench, fence, traffic light, sign |
| wheels | car, bus, truck, bicycle, plane, boat, rocket, hot air balloon |
| signs | coin, money, gift, heart, star, trophy, key, lock, cart, bag, magnifier, gear, target, chart, pin, letter, bell, megaphone, calendar |
| feast | christmas tree, balloon, candle, snowman, pumpkin, firework |

`state` is: a laptop, book or door opens; a mug, glass, bowl or cart fills; lamps, bulbs, screens, candles, a pumpkin and the lights on the tree come on; a window is day (1) or night (0), a house or tower dark (1) or lit (0); a flower opens; the moon waxes; a chart grows; a pizza is eaten; a lock is open (0) or shut (1); a gear turns by one tooth; an arrow is in the target; the lid of a gift is off (0) or on (1); a traffic light is red, yellow, green; a rocket flies with fire (0) or stands (1); a firework goes from the spark to the last stars; a clock shows a time of the day. To move it, build it anew for every frame with another state.

All of them have the measures of the people: 1100 is a grown-up of size 1, 6.5 are one centimetre. A mug is 60 high, so on a flat scene it needs size 4 to be seen, on a table in a room size 1 to 1.5 looks right. Small things a hero holds go into `Gap::Held` with `a.stand(&mug, hand, k, turn, 0.2)`.

## A room of your own

When the ready places do not fit, build the set round your hero: one `Eye`, things on the wall first, then who sits behind the table, then the table and what stands on it, each from far to near.

```rust
const TOP: f32 = 486.0;                                                     // the table top; a chair is 296 high, a grown-up 1100

let eye = Eye::round([0.0, 700.0, -100.0], 1900.0, lerp(0.25, 0.4, t / 6.0), 330.0, 2000.0, p(960.0, 540.0));     // above and aside, and it moves
a.fill(&board(-9.0, -9.0, 1940.0, 1100.0, 0.0, 1), |_| (hex("#4a4a9c"), 1.0));                                     // the wall
a.stand_in(&set.window, &eye, [-420.0, 560.0, -600.0], 1.0, 0.0);           // on the wall: z = -600
a.stand_in(&set.shelf, &eye, [560.0, 0.0, -500.0], 1.0, 0.0);
let (seat, k) = eye.see([-60.0, 330.0, -360.0]).unwrap();                   // his chair, behind the table
who.draw(&mut a, t, |t| {
    let mut q = Pose::stand(seat, k, eye.yaw(0.75));                        // he looks to the right and a little to us
    q.at[1] = seat[1] - 52.0 * k;
    q.legs = [[1.45, 0.05, 1.4, 0.0], [1.5, 0.05, 1.55, 0.0]];
    q.alive(t, 1.0)
});
a.stand_in(&set.table, &eye, [0.0, 0.0, 0.0], 1.0, 0.0);                    // from here on what is before him
a.stand_in(&set.screen, &eye, [270.0, TOP, -20.0], 0.9, -2.2);              // turned towards him, so we see it from behind
a.stand_in(&set.mug, &eye, [-300.0, TOP, 110.0], 1.4, 0.2);
```

- `thing("table")` is 900 wide and 500 deep, larger ones you build. Keep the solids in a struct in a `OnceLock`, build only those anew that change.
- A close-up is the same room with an eye that stands nearer. Hands that lie on the table and a lamp that shines from the screen take their point from `eye.see` too: `eye.see([250.0, 700.0, -40.0]).unwrap().0`.
- What he holds goes into `Gap::Held`, what his arms lie on into `Gap::Table`: paint the table there and what stands on it after him.
- **Outdoors** the same way: sky, ground, then from far to near. What makes it grass are tufts, a few strokes each that go up and apart from one root; strokes that lie flat make a lake of it. A row of bushes hides where the ground ends.

```rust
let eye = Eye::round([0.0, 650.0, 0.0], 2300.0, 0.15, 420.0, 2000.0, p(960.0, 640.0));
let y = eye.see([0.0, 0.0, -60000.0]).unwrap().0[1];                        // where the sky ends
a.fill(&board(-9.0, -9.0, 1940.0, y + 20.0, 0.0, 1), |q| (mixc(hex("#1c2450"), hex("#5a5a90"), q[1] / y), 1.0));
a.fill(&board(-9.0, y, 1940.0, 1100.0 - y, 0.0, 1), |q| (mixc(hex("#3c5a5c"), hex("#2c4a3c"), (q[1] - y) / (1080.0 - y)), 1.0));
let grass = |a: &mut Art, from: f32, to: f32| for i in 0..60 {              // once behind the hero, once before him
    let z = lerp(from, to, i as f32 / 60.0);
    let Some((q, k)) = eye.see([(hash(i, 1, 5) - 0.5) * 2.4 * (2300.0 - z), 0.0, z]) else { continue };
    for j in 0..5 {
        let side = j as f32 - 2.0 + hash(i, j, 6) - 0.5;
        a.brush(&line(&[q, p(q[0] + 9.0 * side * k, q[1] - 34.0 * k), p(q[0] + 24.0 * side * k, q[1] - (75.0 - 9.0 * side.abs()) * k)]), &Brush::new("#5c8458", 9.0 * k).taper(0.1, 0.9));
    }
};
```

- Wide and high: house 3300 x 4100, shop 2400 x 2400, tower 3100 x 7800 and more, tree 4700 x 5000, birch and spruce 7000 high, bush 1600 x 1000, car 2800 x 1000, street lamp 2600 high. So houses and trees stand at z = -5000 to -10000, or one sees a wall and a trunk; `solid.bounds()` tells the size of any other thing. Everything that stands still goes on a sheet (`OnceLock`).
- Behind the face of a hero nothing as bright or as busy as the face: no tree, no lit window.
- Two lines of a floor or stripes of a wallpaper that run where the eye says make the room deep: `eye.see` of both ends, `a.brush` between them.

## A thing of your own

What is not in the list you build from bodies, in the same way as the list was built. Sit down for a minute and think what its real form is made of: boxes, turned bodies, flat shapes with thickness.

```rust
fn robot_vacuum() -> Solid {
    let (shell, dark) = (Mat::new("#e8e4dc").round(20.0).gloss(0.7), Mat::new("#34323e").rough(0.3));
    Solid::new()
        .turned([0.0; 3], &[(0.0, 105.0), (10.0, 115.0), (48.0, 115.0), (58.0, 106.0)], &shell)      // rings from below: height, radius
        .on(Side::Top, move |a, f| f.obj(a, &oval(p(f.wide / 2.0, f.high * 0.6), 30.0, 30.0), &dark, 4.0))
        .block([-60.0, 14.0, 100.0], [60.0, 34.0, 122.0], &Mat::new("#d8503c"))                      // from left lower back to right upper front
}
```

| | |
|---|---|
| `block(lo, hi, &m)`, `pillow(lo, hi, r, &m)` | a box, a box with round edges |
| `slat(corner, right, down, back, &m)` | a box at an angle: a roof, a lid. `corner` is left, upper, front |
| `cut(&shape, back, front, &m)` | a flat drawing with thickness, seen from the front, y goes down, 0 is the ground. `cut_across`: seen from the right. `cut_flat`: lying, seen from above |
| `turned(foot, &[(height, radius)], &m)` | cup, bottle, lamp, trunk; `.smooth()` for a bulb or a bun, `.open(&inside, level, Some(&filling))` for a cup. `turned_along(foot, axis, ...)` for a wheel |
| `pole(from, to, r, &m)`, `ball(mid, r, &m)`, `egg(mid, [rx, ry, rz], &m)` | |
| `sheet(corner, right, down)` | something flat without a body that you paint: a flag, spokes, a fence |
| `card(mid, wide, high)` | a drawing that always looks at us: leaves, smoke, flames |
| `.on(Side::Front, \|a, f\| ...)` | paint on a side of the last body, in its own measures: x right, y down from its left upper corner, `f.wide`, `f.high`. `f.obj`, `f.tone`, `f.pen`, `f.words` lie on it in perspective. `Side::Skin` goes round a turned body, x = 0 is the front |
| `.line(3.0)`, `.hand(300.0)`, `.shadow(0.0)` | width of its outline; smaller number, straighter lines; no shadow for what hangs or flies |
| `.with(&other, at, size)` | put another thing on it |

- Bodies touch, they do not cross: from some angle the wrong one would lie in front. A wheel begins where the side of the car ends.
- Three to eight bodies are enough. The rest is painted on their sides.
- Look at it from four sides before it goes into the film: `a.stand(&it, at, size, turn, 0.25)` with `turn` 0.5, 2.0, 3.6, 5.2 on one sheet.

## Mistakes

| You see | Do |
|---|---|
| It looks like everybody's stock picture | change `seed`, colours and hour, come closer than `world.eye` does, put in the thing that only this story has |
| The hero is lost among the trees | clothes in a colour the place does not have; a glade: another `seed`, or start at another x |
| The words cannot be read before the place | a board or a strip of colour behind them, or the empty part of the sky |
| The same house comes by again | the film walks further than 14400: turn round, cut, or go into another place |
| Nothing happens although all moves | a place is where something happens, not what happens. Go back to the beats |
