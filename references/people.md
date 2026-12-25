# People and other heroes

The engine draws upright heroes for you: a body with volume that can turn, hands that hold, a face that feels, hair, tail, scarf and coat that swing by themselves. You decide who it is and what they do.

**This page is for humans, and for whoever is built like one.** An animal in a coat who lives like a person comes from here as well, and so do robots with arms and legs and a cup with a face. Anybody with another shape you draw yourself, line by line: `bodies.md`. It costs a hundred lines, and it walks, holds and talks just like these. Poses, `touch`, `grab`, faces and acting on this page hold for both.

Somebody walks, runs or jumps: read `moving.md` too. Somebody speaks: `speech.md`. If not, leave them.

**A new cast for every film.** Take nobody from the examples. Two heroes in one picture differ in at least four of these: kind, height, `build`, `trunk`, `tall`, `head`, `gaze`, face, hair, clothes, colour.

**Look at the cast before the film.** Name the heroes at the start of `main`, and `cast out/cast.png` paints each from the front, waving, from the side and from behind, two faces close up, and in the last row all of them as black shapes at their real sizes. If you cannot tell the black shapes apart, change them.

```rust
fn main() {
    cast(&[("anna", anna(), 0.8), ("bear", bear(), 1.0)]);      // name, who, the size they have beside each other
    Film { ... }.run(...)
}
```

## Who

```rust
fn anna() -> Person {
    Person {
        style: Hair::Long,
        hair: Mat::new("#8a4a2c").rough(0.3).flow(1.3, 80.0, 6.0),
        wear: Wear::Coat,
        top: Mat::new("#2f6f62").rough(0.25),
        scarf: Some(Mat::new("#e0b040").rough(0.2)),
        ..Person::new()
    }
}
```

| Field | |
|---|---|
| `skin`, `hair`, `iris` | materials and the colour of the eyes |
| `style` | `Hair::Bob`, `Short`, `Long`, `Tail`, `Curly`, `Bald` |
| `wear`, `top`, `shirt` | `Wear::Sweater`, `Hoodie`, `Tee`, `Tank` (bare shoulders: gym, beach, summer), `Coat` (open over `shirt`), `Dress` (short sleeves, skirt to the knee), `Robe` (wide sleeves, down to the ankles: wizard, princess, monk). The belt of the last two is `shirt`. `Jacket` for the mountains and the city: smooth cloth, zip to the chin, hood, shoulders in the cloth of `shirt`; add `.gloss(0.4)`. `Shell` is no cloth but metal or plastic with seams; its lamp is `shirt` |
| `low`, `legs`, `hose` | `Low::Pants`, `Cargo` (wide, with pockets, gathered above the shoe), `Shorts` or `Skirt`, cut from `legs`. Under a skirt or shorts the legs are bare, with socks; `hose: Some(mat)` gives tights |
| `hat` | `Some((Hat::Cap, mat))`: `Beanie`, `Cap`, `Brim` (straw hat, fedora, sheriff), `Cone` (wizard, witch), `Floppy` (Santa, dwarf), `Helmet`, `Crown`, `Toque` (cook), `Helm` (a knight's, with a guard before the nose; `knight.rs` adds feather and tabard). Band, fur, rim and ball are `shirt` |
| `shoes`, `scarf`, `bag` | the last two are `Option<Mat>` |
| `head` | size of the head: 1.5 a figure from a picture book, 1.25 a child, 1 a youth, 0.88 a grown-up |
| `build` | 0.85 thin, 1 slim, 1.3 broad, 1.6 a wardrobe |
| `muscle` | 0 usual, 0.5 an athlete, 1 a bodybuilder, 1.5 a caricature of one: chest, neck, arms, calves. Show it with `Wear::Tank` or `Tee` and `Low::Shorts`; animals have it too |
| `tall` | length of the legs: 1.15 a beanpole, 1 usual, 0.8 a child, 0.5 a toddler, a dwarf, a mascot. The feet stay on the ground by themselves |
| `trunk` | length of the body with the arms: 1 usual, 0.65 something small and round, a toddler, a stout robot, 1.1 a long back |
| `arm` | length of the arms beside that trunk: 1 usual, 1.3 an ape. **Small animals with a large head need 1.5 to 2** to hold something over it or to reach their own mouth |
| `jaw`, `long` | the face: -1 a pointed chin, 1 a broad jaw; -1 short and round, 1 long |
| `gaze` | `Gaze::Full` (iris and lashes), `Dots` (two black dots, picture book), `Slim` (long and narrow) |
| `nose`, `beard`, `moustache`, `glasses` | 1 is a small nose, 2 a big round one; `moustache: 1.0` is a bushy one, 0.5 a small one |
| `stubble` | 0.3 one day without a razor, 1 three days. It may grow with `t` when a night flies by |
| `pattern`, `print` | what is printed or knitted on the top with its sleeves, a dress, a robe; and on trousers, shorts, a skirt. `pattern: Some(\|a, c\| c.stripes(a, 44.0, 20.0, hex("#28407c")))`, also `c.lines` (down), `c.check(a, 60.0, colour)`, `c.dots(a, 60.0, 11.0, colour)`, or your own: `c.spread(a, 90.0, \|a, at, k, i\| ...)` puts what you draw all over it, `k` how broad it looks there; `c.at(u, v)`, `c.front(u, x)` one place, `c.part` which piece it is. Light and folds stay. A coat of book pages, a shirt with ducks, a football shirt: this, not flat pieces laid over the figure, which end at the arms |
| `headset` | `Some(mat)`: headphones with a microphone, over the hair, a cap or a woolly hat: a player, a pilot, a hotline. Animals wear it too |
| `shades` | `Some(mat)`: sports glasses, one bent lens; an animal wears them on a strap round the head. What it mirrors you paint yourself in `Gap::Head`: `a.with(who.on_head(&q), \|a\| a.clip(&who.lens(&q), \|a\| ...))` |
| `gloves` | `Some(Mat::new("#c87a40").gloss(0.4))`: gloves with a cuff over the end of the sleeve, copper, white, red. Without a cuff a coloured hand reads as a bare one |
| `mitts` | `true`: hands like mittens, for living things and for people of paper or clay; fingers with lines look wrong there |
| `eyes`, `lashes`, `brows` | size of the eyes: 1.1 a child, 1 a youth, 0.85 a grown-up; 1 a dark lid with lashes, 0 a plain one; 1.5 bushy brows |
| `age`, `freckles`, `lips` | wrinkles: 0.4 a father, 1 a grandmother; `lips: Some(hex("#c8404c"))` |

Give people who meet different heads, builds, hair and one colour each, and different faces:

- a man: `lashes: 0.0, eyes: 0.88, brows: 1.5, nose: 1.4, head: 0.92`
- a grandmother: `age: 1.0, eyes: 0.84, lashes: 0.3`, grey hair, glasses, and a bent back (`lean: 0.2` in every pose)
- a child: `size` 0.62 in the pose, `head: 1.25, tall: 0.85, eyes: 1.12, lashes: 0.4`, not a small grown-up
- a toddler: `size` 0.6, `head: 1.35, trunk: 0.7, tall: 0.45, eyes: 1.1`
- a figure for small children: `head: 1.5, tall: 0.5, gaze: Gaze::Dots`
- a giant and a dwarf: `build: 1.6, head: 0.8, jaw: 1.0` beside `tall: 0.45, trunk: 0.8, build: 1.3, head: 1.3, beard: true`.

**Whoever has a leading part gets an outline of their own.** This table gives everybody the same straight trunk with two sleeves, and other hair on it does not make another person. Say first what this one is as a black shape: a pear, a barrel, a hook, a candle, a bell. Then draw that: a belly that goes ahead, a hump, a coat that stands off, skirts like a tent, hair like a cloud. Three ways, all below:

- cloth over the figure, in `Gap::Body` or before `draw`: `who.patch`, or a `blob` hung on `who.hips(&q)`, `on_body`, `arm_at`
- the whole body painted in `Gap::Neck`, under a head of the engine
- everything painted, `Person::own` with `b.face` and `b.hand` (`bodies.md`): works for humans as well as for monsters. The trunk and the coat are yours, the arms come from `b.sleeve`

People who only pass by may stay as the table makes them.

## Animals, robots, things

```rust
let bear = Person { wear: Wear::Hoodie, top: Mat::new("#d8703c"), build: 1.5, tall: 0.6, ..Person::beast(Beast::bear(), "#94623f") };
let tiger = Person::beast(Beast { stripes: Some(hex("#4a2a20")), ears: Ears::Round, muzzle: 0.6, ..Beast::cat() }, "#f0943c");
let robot = Person { build: 1.2, ..Person::robot("#a9bccb", "#7af4dc") };          // metal, light of the face
```

Everything from the table above works for them too: clothes, hats, scarf, glasses, `build`, `tall`, `gaze`. Ears, tail, mane, spines and antenna swing and show the mood.

**`Beast`**: `cat`, `fox`, `dog`, `bear`, `rabbit`, `mouse`, `owl`, `duck`, `hedgehog`, `lion` are starting points. Others that are built the same, a round head on a human body, come from their fields:

| Field | |
|---|---|
| `ears`, `ear` | `Ears::Pointed`, `Round`, `Long`, `Hanging`, `Tufts`, `None`; size |
| `muzzle`, `broad`, `nose` | how far it sticks out (0.2 a cat, 1 a wolf), how wide, colour of the nose |
| `beak` | `Some(colour)`: with `muzzle` above 0.5 a bill, below it a beak |
| `tail` | `Tail::Thin`, `Bushy`, `Ball`, `Up` (wags), `None` |
| `pale`, `mask` | the light fur, a `Mat`: around the mouth, on the tip of the tail; `mask` is how far it goes up: 0 the muzzle alone, 0.4 the cheeks, 1 around the eyes |
| `fluff`, `whiskers`, `stripes` | ragged cheeks, whiskers, `Some(colour)` for stripes |
| `coat` | `Coat::Spines(length)` or `Coat::Mane(length)` around head and neck, 1 is usual, in the colour of `hair`; the tips have the light colour of `hair`. It bristles when the animal is startled |
| `paws` | `true`: a thumb and three thick fingers with pads. `false`: the hands of a human |

| Tried and good | |
|---|---|
| wolf | a grey `fox` with `mask: 0.25` |
| tiger | the line above |
| mole | a dark `mouse` with `Ears::None` and glasses |
| penguin | a black `owl` with `ears: Ears::None, muzzle: 0.2, fluff: 0.0`, and `tall: 0.25, trunk: 0.8, build: 1.3` |
| hamster and everything small and round | `head: 1.6, trunk: 0.62, tall: 0.36, build: 1.25, arm: 1.6`; the hamster is a `mouse` with `ear: 0.7, muzzle: 0.35, broad: 1.2, tail: Tail::Ball` |
| porcupine | a `hedgehog` with `Coat::Spines(1.7)` |

An animal looks small when its head is large beside its body, trunk and legs short, not when `size` is small. A film with a mouse and an elephant needs both.

Fur has broken brush edges. If that looks like a stubbly chin on light fur, give a `skin` of your own: `Mat::new("#f0d0a8").shade("#d09a78", "#8a5a58").rough(0.1)`.

### On four legs

A `Beast` goes upright and has hands. The same animal as a pet, a guard dog, a cat on a roof goes on four legs with `draw_four` and `Paws`:

```rust
let dog = Person { scarf: Some(Mat::new("#d8402c")), ..Person::beast(Beast::dog(), "#b88850") };     // scarf: a collar
let x = |t: f32| 300.0 + 220.0 * t;
let act = |t: f32| Paws::trot(p(x(t), 900.0), 0.6, 1.35, (x(t) - 300.0) / (0.6 * 1.35f32.sin() * dog.tall)).alive(t, 1.0);
dog.draw_four(&mut a, t, act);
```

| | |
|---|---|
| `Paws::stand`, `sit`, `lie` | `(at, size, yaw)`: `at` is on the ground below the middle of the body. The back of a usual one is 380 high at `size` 1, the head reaches about 560 |
| `Paws::walk`, `trot`, `gallop` | one more number, the way it has gone: `(x - x0) / (size * yaw.sin() * who.tall)`. So no foot slides. On the spot: `v * t` |
| `q.to(&other, u)`, `q.alive(t, n)` | between two poses (stand up, sit down: 0.7 s), breath and small movements |
| `yaw` | `PI/2` right, `-PI/2` left, 0 comes to us, `PI` goes away; 1.35 is the usual one, a little of the front shows |
| `head: [turn, nod, tilt]`, `neck` | the turn counts from the body: at `yaw` 1.35 it looks at us with -0.6 to -1.1. `neck` 0 at the ground (sniffs, eats), 0.6 usual, 1 proud |
| `tail`, `wag`, `arch`, `face` | tail 0 hangs, 1 stands; `wag` 1 is joy; `arch` 1 a cat's hunch; faces are those of people |
| `feet`, `spine` | each foot ahead and up from its place (right fore, left fore, right hind, left hind), chest and hips ahead and up: for a jump, a raised paw, a bow |
| `who.mouth_at4(&q)`, `on_head4`, `collar_at`, `back_at` | for a ball or a stick it carries, a hat of your own, the end of a leash, a rider |

The build is in the same fields: `trunk` length of the body, `tall` of the legs, `build` how fat, `arm` the neck, `head`. Dachshund: `tall: 0.45, trunk: 1.5, build: 0.75`. Bear: `build: 1.4, head: 1.1`. A kitten or puppy: `size` 0.6, `head: 1.35, tall: 0.75, trunk: 0.8`. `paws: false` gives hooves in the colour of `shoes`. Dogs, cats, foxes, wolves and bears are good; a horse or a cow gets the head of a fox, so paint its head yourself on `on_head4`. Hats and glasses work, clothes do not.

**A thing with a face** you paint yourself, the engine gives it arms, legs and a face:

```rust
fn tooth(a: &mut Art, turn: f32) { ... }                       // hips at (0, 0), up to about -430; `turn` for what is on its sides
let hero = Person::thing(Thing { paint: tooth, face: [0.0, -230.0, 1.0], flat: false, arms: p(110.0, -180.0) });
```

`face` is where the face is and how large: at 1 the eyes are 42 left and right of its middle, the whole face about 150 wide. `arms` is how far from the middle and how high the arms begin; the shoulders follow from it, so leave `build` alone. Arms are 21 thick, so a thin handle needs short `arms` and nothing important where they hang. `flat: true` for what has no depth: a phone, a card, a letter, a leaf; it gets narrow when it turns, and when `turn.cos()` is below 0 you paint its back. `top` is the colour of arms and legs, `skin` that of the gloves, `mitts: true` makes them thick and simple. `paint` is a plain function: if the thing changes during the film (it melts, its hair stands on end), take the moment from `a.time`. What goes along with it, sparks, a cable, a flag, finds its place with `who.on_thing(&q).go(p(x, y))` in the measures in which it was painted; `on_head` is only its face. Anything the user sells, teaches or loves can be the hero: a product, a planet, an organ, a letter of the logo. `card(x, y, w, h, r)` is a rectangle with round corners.

**The user's own character** begins with its outline, not with this table: is it built like a human or like one of these animals, then take that kind, its colours, ears, face and clothes, and paint on what is special about it, see below. Is it built differently, draw it, `bodies.md`. Compare with their picture (`drawing.md`).

## What you add yourself

`draw_between` lets you paint into the figure. Your closure is called once for each gap, from the back to the front, and paints in the scene:

```rust
who.draw_between(&mut a, t, act, |a, gap| {
    let q = act(t);
    match gap {
        Gap::Body => badge(a),                                           // on the clothes, under both arms: an apron, lapels, a number, a bag's strap
        Gap::Table => table(a),                                          // before the body, under the lower arms
        Gap::Neck => {}                                                  // over the shoulders, behind the head: a hood, a big collar
        Gap::Head => a.with(who.on_head(&q), |a| flower(a, p(70.0, -80.0))),   // on the head, under a hand that comes before it
        Gap::Held => cup(a, who.hand(&q, 0)),                            // in the hands, under the fingers
    }
});
```

What is behind everything (wings, a cape, a shell) you paint before the figure, what is before everything after it.

| Place | |
|---|---|
| `who.on_head(&q)` | the frame of the head: (0, 0) is its middle, the radius is 100, y goes to the chin. Moves, tilts and grows with it |
| `who.around_head(&q, angle, y, far)` | a point on the round of the head in that frame, and how much it is on our side: below 0 it is behind. `angle` 0 the nose, PI/2 the left ear, `far` 100 the skin. Horns, a donut on a spine, a bandage that go round when the head turns |
| `who.face_at`, `nose_at`, `mouth_at`, `hand(&q, i)`, `hips(&q)` | middle of the head, tip of the nose, lips, palm, hips, all in the scene |
| `who.patch(&q, &[(angle, up), ...])` | a piece of cloth round the trunk as a shape, for `Gap::Body`: `angle` 0 the middle of the chest, PI/2 the left side, PI the back; `up` 0 the hem, 0.45 the waist, 0.7 the chest, 1 the neck. What is on the other side is not there. A bib: `[(-0.6, 0.85), (0.6, 0.85), (0.8, 0.2), (-0.8, 0.2)]` |
| `who.on_body(&q, angle, up)` | the frame of one place on the clothes, gets narrow when it turns away. A badge: `if who.around_body(&q, 0.3, 0.7).1 > 0.1 { a.with(who.on_body(&q, 0.3, 0.7), \|a\| badge(a)) }` |
| `who.arm_at(&q, i)` | `[shoulder, elbow, wrist]` in the scene: for what lies along an arm, a snake, a plaster cast, a sleeve of your own |

**A body of your own under a head of the engine** (a hamster like a pear, a snowman, a ghost): `build: 0.4, trunk: 0.6, tall: 0.3`, paint the body in `Gap::Neck`, it covers the figure and lies under the head; arms of your own go from its shoulders to `who.hand(&q, i)`. `cast` shows such a hero without what you paint: look at him with `frame`. A headband or a bandage goes on the forehead above the brows, y -62 to -80: across them it looks like dirt.

**Measures**, times `size`: from the hips up `230 x trunk` to the shoulders, up `12 + 292 x trunk + 116 x head^0.7` to the middle of the head, whose radius is `110 x head`. Down `44 + 498 x tall` to the ground. Shoulders are `71 x build` from the middle. An arm is `160 x trunk x arm` to the elbow, `146 x trunk x arm` to the wrist, 100 more to the finger tips. The hips are at `who.hips(&q)`: `q.at` is right only for somebody who sits or has usual legs.

## Pose

```rust
let q = Pose::stand(p(900.0, 980.0), 0.8, 0.4);          // point between the feet, size, turn
```

`size` 1.0 is a person 1100 pixels high, so 0.8 fills a 1080 frame. `yaw`: 0 looks at us, 1.2 to the right, -1.2 to the left, 0.3-0.7 is best for acting.

Everything in a pose is a field you can change:

| Field | Radians, 0 hangs straight down. Index 0 is the person's own right side |
|---|---|
| `arms[i]` | `[forward, away from the body, elbow, lower arm outwards (minus: across the chest), wrist (minus: fingers down, plus: up), roll of the hand]`. They count from the body: with `lean` the arms go forward too |
| `legs[i]` | `[forward, outwards, knee, foot]` |
| `head` | `[turn against the body, nod (plus looks up), tilt]` |
| `lean`, `side`, `twist` | bent forward, to the side, shoulders against the hips |
| `grip[i]` | `REST`, `OPEN`, `CUP`, `FIST`, `PINCH` (a small thing between two fingers), `POINT`, `HOLD` (a flat thing: sheet, card, plate, book; the thumb on one side, the fingers on the other); `OPEN.to(&CUP, 0.4)` is between two |
| `face` | see below |
| `wind` | air that blows hair and cloth: `p(60.0, -5.0)` is a gust |

**Sitting** is a pose too: `q.legs = [[1.45, 0.05, 1.4, 0.0], [1.5, 0.05, 1.55, 0.0]]` with `q.at[1] = seat - 52.0 * q.size`. The floor is where the feet are: `q.at[1] + who.reach(&q) * q.size`. Paint the chair first and give the hands something to do. **To sit down** he bends forward, his hips fall back while his feet stay: move `q.at` from standing to sitting, `who.step_to(&mut q, i, ahead, down)` puts each foot back in its place, then `to` the pose above. Stairs and a foot on a ball go the same way.

**Do not guess angles for a hand that has to be somewhere.** Say where, and the arm finds its way:

```rust
let f = anna().face_at(&q);                              // middle of the head in the scene
anna().touch(&mut q, 0, p(f[0] - 20.0, f[1] + 90.0));    // right hand to the chin
```

`touch` brings the middle of the palm there, with `PINCH`, `POINT` and `HOLD` the finger tips. Set `yaw`, `lean`, `head` and `grip` first, `touch` afterwards. If you change `legs`, put the person back on the ground: `q.at[1] = ground - anna().reach(&q) * q.size`. A push or a jump that moves `at` comes before `touch` as well, or the hands go along and leave the thing they hold.

**A handle, a stick, a bar, a tool, a cable, a rope: `grab`**, not `touch`. The hand lies across it, closes to a fist, takes something thick by its near edge and something thin between two fingers. What it holds goes into `Gap::Held`: there the engine paints the fingers round it, from every side of the hero.

```rust
let act = |t: f32| {
    let mut q = Pose::stand(p(700.0, 1000.0), 0.8, 0.6).alive(t, 0.0);
    let (at, along) = (p(860.0, 560.0), 1.2 + 0.4 * (t * 2.0).sin());    // the thing says where it is and how it lies: 0 lies, PI / 2 stands
    who.grab(&mut q, 1, at, along, 18.0);                                // hand, where, along what, how thick
    (q, at, along)
};
who.draw_between(&mut a, t, |t| act(t).0, |a, gap| if let Gap::Held = gap { let (_, at, along) = act(t); a.with(Aff::at(at, along, 1.0, 1.0), |a| hammer(a)) });   // hammer: its handle lies on the x axis, the grip at (0, 0)
```

Two hands on a bar are two calls of `grab` with the same `along`. Do not paint the thing after `draw`: then it lies over the fingers, and nobody believes the hand.

**Arms that work**, for every kind of hero. Start from these numbers, then `touch` to the point:

| | `arms[i]` | then |
|---|---|---|
| hands on the edge of a table, hanging over | `[0.5, 0.3, 1.0, 0.1, -1.0, 0.0]` | `touch` 40 below the edge |
| lower arms on the table, hands folded | `[0.9, 0.3, 1.0, -0.9, 0.1, 0.0]` | `touch` 40 left and right of the middle |
| both hands around a cup | `[0.6, 0.3, 1.0, -0.4, 0.2, -0.5]`, grip `HOLD` | `touch` its two sides |
| chin on the fist | `[0.9, 0.3, 2.0, -0.3, 0.0, 0.0]`, `FIST` | `touch` `on_head(&q).go(p(-34.0, 118.0))`, tilt the head to it |
| hands on the hips | `[-0.35, 0.85, 1.2, -0.75, -0.6, 0.0]`, `FIST` | |
| arms crossed (from the front) | right `[0.45, 0.25, 1.5, -1.15, 0.0, 0.0]`, `REST`; left `[0.55, 0.25, 1.6, -1.15, 0.0, 0.0]`, `FIST` | |
| a shrug | `[0.3, 0.45, 1.5, 0.85, 0.5, -1.4]`, `OPEN` | brows up, head tilted |
| hands on the cheeks: delight, horror | `[1.0, 0.5, 2.0, 0.0, 0.0, 0.0]`, `OPEN` | `touch` `on_head(&q).go(p(-100.0, 60.0))` and `p(100.0, 60.0)` |

**Drinking.** By hand the cup lands at the nose. `sip` brings it to the lips, tips it, leans the head back and puts the fingers round it, for every hero and from every side:

```rust
let act = |t: f32| {
    let mut q = Pose::stand(p(700.0, 1000.0), 0.8, 0.9).alive(t, 0.0);
    let cup = who.sip(&mut q, 0, p(790.0, 520.0), 0.9, smooth(1.0, 1.7, t) * smooth(3.2, 2.6, t));    // hand, where the rim waits, size, 0 waits and 1 drinks
    (q, cup)
};
who.draw_between(&mut a, t, |t| act(t).0, |a, gap| if let Gap::Held = gap { a.with(act(t).1, |a| mug(a)) });   // mug: rim at (0, 0), 80 wide, bottom at (0, 100)
```

**At a table, a counter, a desk, a wheel** the hero sits or stands behind it, and the table goes into `Gap::Table`: it covers body, legs and an arm that hangs down; lower arms that reach forward lie on it. **With one thing in both hands behind a table** (a gamepad, a book, a wheel): `at` as for sitting, `touch` both hands to the two sides of the thing, 90 to 120 units above the edge, and paint the thing in `Gap::Held`: it lies over the sleeves and under the fingers. Its edge is at about `q.at[1] - 70.0 * size * trunk`, the height of the elbows when the arms hang. Somebody small gets a higher chair, not a lower table: raise `at`.

## Acting

```rust
fn act(t: f32) -> Pose {
    let calm = Pose::stand(p(900.0, 980.0), 0.8, 0.4);
    let mut wow = calm;
    wow.face = Face::WOW.look(0.7, -0.4);
    wow.head = [0.2, 0.15, 0.05];
    wow.lean = -0.08;
    let f = anna().face_at(&wow);
    anna().touch(&mut wow, 0, p(f[0] - 130.0, f[1] + 60.0));     // beside the cheek
    wow.grip[0] = OPEN;
    // second when it is reached. The same pose twice is a hold
    play(&[(0.0, calm), (1.2, calm), (1.5, wow), (2.6, wow), (3.0, calm)], t).alive(t, 0.0)
}
anna().draw(&mut a, t, act);
```

`draw` takes the function and not a pose, because hair and cloth look back at where the body was. `act` therefore has to work for any `t`, also before the start. `play` lets eyes go first, then the body, hands last, a little too far and back. `alive` adds breath and weight; the second number makes two people breathe differently.

- **Pose, hold, pose.** A change takes 0.25-0.45 s, a hold 0.4-1.2 s. Before a big move put a small one the other way 0.15 s earlier.
- **The whole body says it.** A wow only in the face is a mask: head back, shoulders up, hands open.
- **Hands do something.** Hold, point, touch the face, push up glasses. Two arms that hang are a passport photo.
- **Hands stay off faces**, one's own and the neighbour's, also on the way between two poses: go through the frames in between.
- **A wave** comes from the elbow, the wrist 0.05 s later: `q.arms[0][3] += 0.26 * (t * 17.0).sin(); q.arms[0][4] += 0.2 * (t * 17.0 - 0.9).sin();`

## Faces

`Face::CALM`, `JOY`, `LAUGH`, `WOW`, `SHOCK` (eyes like plates, for the joke), `SAD`, `EFFORT`, `SLEEPY`, `YAWN`, each with `.look(x, y)` from -1 to 1. In between: `Face { smile: -0.1, brow: 0.7, ..Face::CALM }`. Fields: `eyes` (0 shut, 0.35 half asleep, 1.3 wide, 1.7 like plates), `squint`, `look`, `brow`, `frown` (minus is sad), `open` (1 a shout, 1.5 a yawn), `smile`, `wide`, `blush`, `fear` (1: the iris is a point in the white, an animal lays its ears flat), `tired` (1: a night without sleep, dark rings under the eyes).

- Shut eyes sleep with `squint` below 0.5 and laugh (^ ^) above it.
- Eyes tell the viewer where to look: let them go to the thing 0.2 s before the head does.
- Everybody blinks on their own, but not while they are surprised or strain. A face that must not blink in the moment of the joke: `eyes` 1.1 or more, or `frown` 0.56.
- Sweat, stars, hearts, Z Z Z and steam from the ears come ready: `api.md`, "signs at a head".
- A narrow muzzle has a small mouth. An animal that yawns, sings or shouts needs `broad` 0.8 or more, or a close-up.
- Foam, crumbs and moustaches sit between `nose_at` and `mouth_at`; on the lips they hide the smile.

## Things in the hand

```rust
anna().draw_holding(&mut a, t, act, |a| {
    let h = anna().hand(&act(t), 0);
    cup(a, p(h[0], h[1] - 20.0));                        // behind the fingers, in front of the body
});
```

**Before the hand has it, the thing is painted after the figure**, from the moment of the grip on inside `draw_holding`. Otherwise a hand that only reaches for it lies on top, with a cut-off wrist.

For something held with two hands decide where the thing is, then `touch` both hands to its edges with the grip `HOLD`, not the other way round. The engine then puts the fingers behind it and the thumbs before it.

- Cups, glasses and phones look best with `HOLD` too. `arms[i][5]`, the roll, decides which side of the hand one sees. Somebody who walks to the right with a cup or a phone in the right hand: roll -1.2, it lies in the palm, thumb on our side, fingers behind it (with 0 the back of the hand covers it). A near hand under a sheet with the thumb in front: wrist 0.8, roll -1.9.
- A microphone, a torch, a hammer: `grab`, see above. Let it come from somewhere: the hand dips behind the desk without it and comes up with it.
- What is held out to the viewer grows: twice as big at the end, its far end shorter (`microphone` in `examples/talk.rs`).
- Fingers that point straight at us have no direction in the picture and may flip within one frame. Bend the wrist (`arms[i][4]` = -0.5) or bring the hand lower; look at every frame of such a move.
- **Something flat that hits** (a slipper, a fly swatter, a ruler): `touch` with the grip `FIST`. `grab` opens the hand as soon as the thing lies flat.
- **At the height of the face the far hand works**, the near one would cover it.
- **A finger that hits something exactly**, a button, a string, a key: `touch` after `play` and `alive`, not in the poses you hand to `play`. Its springs arrive late.
- A wide sleeve (`Robe`, `Dress`) on an arm that points at us shows its opening, round as a bowl. Let that arm hang or reach to the side.
- A hand that just misses something: keep the thing 40 units farther from the shoulder than the arm is long, or the palm lies on it.

**Drinking and eating.** The lips are at `who.mouth_at(&q)`: put the rim of the cup there, tilt the cup by 0.5 or more and let the hand hold its side. Bring the head 0.1 down to it first, then `head[1]` goes up with the cup. No steam while it is at the mouth.

**A hat on its own**, taken off, thrown, blown away: `who.draw_hat(&mut a, at, size, [spin, nod, turn])` paints the hat of a person without the person, also from below. `people.rs` lets one fly through the whole film: `Person { hat: None, ..who }` from the moment it is off.

## Before you go on

Look at the full frame and at one crop each of face and hands. Common faults:

| You see | Do |
|---|---|
| Arm goes through the body, elbow on the wrong side | start `touch` from arms that are already roughly there: `q.arms[0] = [0.6, 0.2, 1.4, -0.2, 0.0, 0.0]` |
| A hand without an arm on the table | the table goes into `Gap::Table`, not into `draw_holding` |
| Stands like a doll | weight on one leg (`stand` does it, do not even it out), head tilted, `yaw` not 0 |
| Floats | no shadow: `a.soft` with a flat oval under the feet, before the person |
| Two heroes look alike | another `kind`, `head`, `build`, `trunk`, `tall`, `gaze`, hair and height |
| Person melts into the set | paler and thinner outlines behind: `a.style.ink = mixc(a.style.ink, hex("#c08a70"), 0.7)` while painting the set |
| Lines flicker when somebody enters | `a.steady(number, \|a\| who.draw(...))` with a fixed number for each person |
