# A body of your own

The people and animals of the engine all have one build: two legs, two arms, a round head on a short neck. Whoever is built differently you draw, every line of it. `Person::own` puts your drawing on the same bones, and then it does what the others do: `Pose::walk`, `touch`, `grab`, `sip`, `play`, `alive`, `Talk::on`, `draw_between`, `cast` and `check` all work. So never take a ready animal and paint it over because "it can already walk and talk". Yours can too.

`examples/own.rs` is a whole film of 9 seconds with two of them: a heron with knees that bend backwards and a neck like a hose, and a crab with eyes on stalks and six feet. Read it for how, and draw your own.

## First on paper

Write this before any code, five lines are enough:

1. **Outline.** What is it as a black shape? How many legs and arms, how long is the neck, what does it stand, lie, hang or float on? Two or three things by which one knows it, made larger than in life.
2. **Parts from back to front**: far limbs, tail, trunk, near limbs, head.
3. **Which bone carries which part** (table below), and what hangs loose.
4. **Where is the face?** On a head, on the trunk, on a stalk. Which parts speak: lips, a beak, a flap, the whole body?
5. **How does it move from place to place?** It crawls, hops, scuttles, rolls, drifts. That is half of who it is.

Look at the thing itself if you can (a photo on the web, the user's picture) for its proportions, never to copy a drawing.

## A whole one

```rust
fn turtle(a: &mut Art, b: &Body) {
    let s = b.turn.sin();                                             // 1 looks to the right: it multiplies every x of a side view
    let x = |x: f32, y: f32| p(x * s, y);
    let skin = Mat::new("#9cb868").shade("#5c7c4c", "#2c4438").lit("#e4f0a8").rough(0.2);
    let shell = Mat::new("#b87840").shade("#7c4434", "#442434").lit("#f0c078").rough(0.25);
    let way = b.pose.at[0] / b.pose.size;                             // how far it has come: the feet follow the ground, not the clock
    let foot = |a: &mut Art, at: f32, phase: f32, low: f32| {
        let d = step(way * s, 150.0, phase);
        let [h, k, f] = bend(x(at, 20.0), p((at + d[0]) * s, low + d[1]), 74.0, 72.0, -s);
        a.obj(&tube(&line(&[h, k, f, p(f[0] + 26.0 * s, f[1] + 4.0)]), |u| lerp(78.0, 50.0, u)), &skin.round(24.0), 6.0);
    };
    foot(a, 110.0, 0.5, 108.0);                                       // far legs first, a little higher on the ground
    foot(a, -130.0, 0.25, 108.0);
    a.obj(&tube(&line(&[x(-190.0, 30.0), x(-250.0, 52.0), p(-296.0 * s + b.drag[0], 40.0 + b.drag[1])]), |u| lerp(46.0, 8.0, u)), &skin.round(12.0), 5.0);
    let head = b.head.go(p(0.0, 0.0));
    let neck = tube(&rope(x(120.0, 0.0), p(head[0] - 20.0 * s, head[1] + 20.0), 250.0, s, 1.0), |u| lerp(96.0, 70.0, u));
    let skull = Shape { pts: blob(&[x(-86.0, 10.0), x(-60.0, -70.0), x(30.0, -88.0), x(112.0, -34.0), x(118.0, 22.0), x(60.0, 62.0), x(-40.0, 66.0)]).pts.iter().map(|q| b.head.go(*q)).collect(), closed: true };
    a.contour(&neck, &skin, 12.0);                                    // one outline round both, then one body without a seam
    a.contour(&skull, &skin, 12.0);
    a.form(&[&neck, &skull], &skin.round(34.0), None);
    // not in the frame `b.trunk`: here the trunk is the neck, and the shell does not lean with it
    let dome = blob(&[x(-226.0, 34.0), x(-200.0, -80.0), x(-100.0, -168.0), x(30.0, -168.0), x(136.0, -76.0), x(166.0, 30.0), x(0.0, 56.0)]);
    a.obj(&dome, &shell.round(76.0), 7.0);
    a.clip(&dome, |a| for (i, (cx, cy)) in [(-120.0, -56.0), (-22.0, -92.0), (74.0, -52.0)].into_iter().enumerate() {
        a.obj(&cut(&[x(cx - 46.0, cy + 6.0), x(cx - 22.0, cy - 42.0), x(cx + 26.0, cy - 42.0), x(cx + 48.0, cy + 6.0), x(cx + 24.0, cy + 48.0), x(cx - 24.0, cy + 48.0)], 5.0, i as i32), &shell.round(16.0).seed(i as i32), 4.0);
    });
    foot(a, 90.0, 0.0, 122.0);
    foot(a, -150.0, 0.75, 122.0);
    b.eye(a, b.head.go(x(42.0, -26.0)), 0.8, s.signum());
    let mouth = b.lips(b.head.go(x(74.0, 26.0)), 30.0);               // opens with the voice, in our colours
    a.tone(&mouth, hex("#5c2438"), 1.0);
    a.pen(&mouth, 5.0, a.ink);
}
fn old_shell() -> Person {
    Person { head: 0.8, trunk: 0.5, tall: 0.16, ..Person::own(turtle) }
}
let act = |t: f32| {
    let mut q = Pose::stand(p(500.0 + 60.0 * t, 900.0), 1.1, 1.2).alive(t, 0.0);
    q.lean = 0.9;                                                     // the bones of the trunk are its neck: it reaches forward
    talk().on(q, t - 1.0)
};
old_shell().draw(&mut a, t, act);
```

Begin with `Person::own(bones)`: it paints the bare bones with their names and measures. Then paint over them from back to front, and look at `cast` after the first ten shapes.

## What the bones give

Everything in `paint` is in the measures of the figure: the hips are (0, 0), y goes down, `size` is already in it. `tall`, `trunk`, `arm`, `build`, `head` of the person set how long the bones are.

| `b.` | |
|---|---|
| `trunk`, `head` | frames for `a.with(b.trunk, \|a\| ...)`. Trunk: hips (0, 0), neck (0, -292 x `trunk`), leans with the body. Head: middle (0, 0), radius 100, nods and tilts |
| `arm[i]`, `leg[i]` | `[shoulder, elbow, wrist]`, `[hip, knee, ankle]`; `tip[i]` finger tips, `toe[i]`; 0 is its own right side. The sole is 39 below the ankle |
| `near`, `behind[i]` | the side that is nearer to us; that arm is behind the trunk now |
| `turn`, `face_turn`, `away` | how trunk and head are turned: 0 to us, PI/2 to the right. `turn.sin()` as a factor of x turns a side view round without a jump |
| `trail`, `drag` | how far loose things stay behind, on the head and on the trunk: add it to their free ends, 1.5 times for something light |
| `pose.face` | `open` 0..1 the voice, `wide`, `smile`, `brow`, `frown`, `look`; `lids()` how far the eyes are open, with the blinking |
| `pose.own[0..12]` | numbers of your own in every `Pose`: how far a claw is open, how much has burnt, where a third hand is. `play` carries them from pose to pose |
| `t`, `who` | seconds; the person, for its colours: `b.who.skin` |

| Ready pieces, only if they suit | |
|---|---|
| `b.face(a)` | eyes, brows and a mouth that speaks, on the head; `face_in(a, frame)` somewhere else |
| `b.eye(a, at, size, side)`, `b.lips(at, wide)` | one eye anywhere; only the opening of a mouth, for your own colours |
| `b.hand(a, i)`, `b.hand_at(a, &OPEN, at, angle, side)` | a human hand on arm `i`, closes over what it holds; one more hand anywhere. After a bare arm in the colour of `skin` it grows out of it, a sleeve comes after the hand |
| `b.sleeve(a, i, Some(&trunk), &coat)` | the whole arm `i` with elbow, sleeve and hand, grown out of a trunk you have painted with `coat`; it follows the pose and holds what comes into `Gap::Held`. `None` before the trunk for the arm that is `b.behind[i]`. The cut is `who.wear`: `Coat`, `Robe` with wide sleeves, `Tee`, `Tank` for a bare arm with `skin` as `coat`. A body and a coat of your own with these arms is the quickest way to a human nobody has seen |
| `b.pattern(a, &trunk, &coat)` | `who.pattern` (`people.md`) on that trunk, as on the sleeves; before the sleeves |
| `a.grow(&body, &way, \|u\| lerp(60.0, 40.0, u), &m, 6.0)` | an arm, a wing, a leg, a neck that lies on the body it belongs to and grows out of it: `way` from the joint inside `body` to the end, the same material. No seam, no sausage end. Not only here: for every limb you draw, also of humans, also a sleeve on its coat |
| `b.gap(a, Gap::Table)` | where what `draw_between` brings is painted; needed only if it does not belong on top |

| Your shape | How |
|---|---|
| legs that bend backwards, more legs than two | `step(way, stride, phase)` says where each foot is, nothing slides; `bend(hip, foot, thigh, shin, side)` finds the knee, `side` -1 is the other way |
| no legs: it floats, crawls, rolls | leave them out and end the trunk as you like; set `q.at`, turn a wheel by the way it has gone |
| neck, tail, trunk, tentacle, hose | `rope(from, to, long, side, turns)`: always the same length, folds when the ends come together. Then `tube` |
| more arms | their hands go to points you give, by `pose.own` or by `b.t`; `bend` or `rope` from the trunk to them, far ones first. One must be able to count them at any moment: every arm in another direction, a gap or a shadow (`a.soft`) between two that cross, the far ones darker. Six folded arms of one colour are a knot |
| wings | `arm[i]` is the front edge, the feathers or the skin hang on it |
| the neck is most of it | let the bones of the trunk be the neck: `lean` lays the head down, the body hangs behind the hips |
| the body is the head | `Person::own(paint).face_on(x, y, size)`: then `on_head`, `mouth_at` and `b.head` are there |
| beak, jaw, lid of a box | two shapes, turned against each other by `pose.face.open` |
| fur, flames, slime, cloud, ash | the edge from `b.t` and `noise`; the free ends from `trail`. What burns, melts or falls apart follows one number in `pose.own` |

## A real arm on a figure without bones

A bust at a window, a figure you paint shape by shape, a portrait: no `Person::own`, and still no tube for an arm. `arm_on` takes a shoulder and a place for the hand; elbow, sleeve, wrist and fingers follow from that, as long and as bent as an arm can be.

```rust
let coat = Mat::new("#7a4a30").round(40.0);
let who = Person { wear: Wear::Coat, top: coat, gloves: Some(Mat::new("#c87a40").gloss(0.4)), ..Person::new() };
a.obj(&trunk, &coat, 6.0);
let (left, right, k) = (p(612.0, 420.0), p(788.0, 420.0), 0.86);     // shoulders: at the edge of the trunk, a little below the neck
who.arm_on(a, Some(&trunk), &Reach::to(1, right, p(706.0, 330.0), k, POINT), |_| {});
let lamp = p(480.0, 560.0);
who.arm_on(a, Some(&trunk), &Reach::grab(0, left, lamp, k, PI / 2.0, 22.0), |a| lantern(a, lamp));
```

- Arm 0 is on the left in the picture, 1 on the right. `k` is the size: at 1 the arm is 300 long with an outline of 6, and the shoulders are about 200 apart. Measure your trunk: an arm hangs down to the middle of the thigh.
- `Reach::to(arm, from, to, k, grip)` points, touches, waves, hangs (`REST`, to a place beside the hip). `Reach::grab(arm, from, to, k, along, thick)` closes round a thing: `along` its direction, 0 lies, PI/2 stands. What is held is painted in the last argument, and nowhere else: the engine puts it under the fingers or under the whole hand.
- `None` instead of `Some(&trunk)`, before the trunk: the far arm. Fields to change with `Reach { yaw: 0.8, ..Reach::to(..) }`: `yaw` for a figure turned aside, `wrist`, `roll`, `elbow: Some(1.0)` for an elbow out to the side (0 is at the ribs; by itself it is low, and as high as the grip needs it).
- A stick that swings through more than a quarter makes the hand take it from the other side, as in life. In a film cut there, or turn it less.
- What comes back is `[shoulder, elbow, wrist, hand]`: for a bracelet, a snake, a shadow.
- `who.print_on(a, &trunk, &coat, 0.0)` puts `who.pattern` on the trunk, the sleeves have it by themselves.

## So that it is as good as the ready ones

- **Volume.** `.round` about half the width of the part, own `.shade` and `.lit`, a shadow of the head on the neck and of the arm on the trunk (`a.soft` in `a.clip`). Several shapes that are one body: `contour` for each, then one `form`.
- **Three sizes of form**: the large outline, five to ten parts, then small things that tell who it is: scars, spots, a stamp on the shell. Without the third it looks like an icon.
- **Eyes of its own.** The eyes, brows and small smile of the engine on a lighthouse, a whale and a cup make cousins of them. Decide how this one looks: two lit windows, a slit, a ball on a stalk, a rivet, a hole with a spark in it, no eyes and the whole body looks. `b.face` is for those who are meant to look human. Pink cheeks only when it is ashamed or in love.
- **A shut eye is one bent line.** The outline of the ball goes away together with the ball. A ring filled with skin looks like an empty socket, and it always seems to blink on the punch line.
- **Limbs grow out of the trunk.** A near one lies on it with `a.grow`, a far one is painted before it. `a.obj(&tube(..))` on top of a body is a sausage laid on the belly: critics find it in every film. The joint is where it is in life: a shoulder at the height of the neck, a wing at the breast, a thigh at the side of the belly. A hand that holds something hangs on an arm that one can see: no stump that comes out from under a beard, the whole way from the shoulder over the elbow to the hand.
- **What goes out of sight goes on there.** Draw the whole whale and the whole arm, then lay water, card or envelope over it. A tail that comes up again lies on the line of the back.
- **It acts with what it has.** Without hands it points with its nose; without brows the lids and the whole outline say it: stretched for joy, a puddle for grief.
- **Weight.** It sinks when it lands, the loose parts arrive later, a soft body gets broad when it is short.
- **No jumps.** Shapes follow from smooth numbers; `if` only for what is hidden at that moment. From front to side a body is two drawings: cut, or `a.fade` one over the other during a fast turn.
- **The same hand.** Beside people of the engine give it the same outline (`6.0` in these measures) and the same light.
- **Voice**: `who.throat()` cannot know how it sounds. Choose one by name and change it, `speech.md`.
- A body whose drawing changes altogether from pose to pose (a face that eats in a close-up) goes better as whole drawings with `Reel`, `api.md`; `ramen.rs` shows it.
