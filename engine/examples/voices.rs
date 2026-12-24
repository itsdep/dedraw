//! Fourteen heroes, fourteen voices: every throat of the engine says a line, and the lips go with it.
//! Take a voice from here with `Talk::words("...", 0.0).murmur(&Throat::duck())`, or let the hero choose: `.murmur(&who.throat())`.
use dedraw::*;
use std::sync::OnceLock;

const W: f32 = 1920.0;
const H: f32 = 1080.0;
/// Before the first word and after the last one of each.
const REST: f32 = 0.45;

struct Turn {
    name: &'static str,
    who: Person,
    size: f32,
    talk: Talk,
    from: f32,
    long: f32,
}
fn cloth(c: &str) -> Mat {
    Mat::new(c).rough(0.2).flow(1.3, 70.0, 6.0)
}
fn hair(c: &str, lit: &str) -> Mat {
    Mat::new(c).lit(lit).rough(0.3).flow(1.3, 80.0, 6.0)
}
fn sheet(a: &mut Art, turn: f32) {
    let x = turn.sin() * 10.0;
    let s = blob(&[p(-104.0, 6.0), p(-112.0, -170.0), p(-70.0, -300.0), p(0.0, -330.0), p(70.0, -300.0), p(112.0, -170.0), p(104.0, 6.0), p(60.0, -22.0), p(20.0 + x, 8.0), p(-24.0 + x, -22.0), p(-66.0, 8.0)]);
    a.obj(&s, &Mat::new("#eaf0ff").shade("#a9b4e4", "#6c74b8").round(60.0).glow(0.25), 6.0);
}
fn hero(name: &str) -> (Person, f32, &'static str) {
    let base = Person::new();
    match name {
        "man" => (Person { style: Hair::Short, wear: Wear::Coat, top: cloth("#35507c"), stubble: 0.5, jaw: 0.5, ..base }, 1.7, "Good evening. The meeting is at nine. Bring coffee."),
        "woman" => (Person { style: Hair::Curly, hair: hair("#8c3420", "#d8743c"), top: cloth("#2f8a86"), lashes: 1.0, ..base }, 1.7, "Hello! I drew this myself. Do you like it?"),
        "child" => (Person { head: 1.45, tall: 0.55, freckles: true, wear: Wear::Tee, top: cloth("#e85c6c"), hair: hair("#b8762c", "#f0c060"), ..base }, 1.45, "Mom! Mom, look! There is a dragon in the kitchen!"),
        "old man" => (Person { style: Hair::Bald, beard: true, age: 1.0, glasses: true, hair: hair("#c8c8d0", "#ffffff"), wear: Wear::Sweater, top: cloth("#7a5a3c"), ..base }, 1.7, "When I was young, we drew with a stick. In the snow."),
        "old woman" => (Person { age: 1.0, style: Hair::Curly, glasses: true, lashes: 1.0, hair: hair("#dcd8e4", "#ffffff"), wear: Wear::Dress, top: cloth("#8c5ca0"), ..base }, 1.7, "Sit down, dear. You are so thin! Have a pie."),
        "robot" => (Person { build: 1.2, ..Person::robot("#a9bccb", "#7af4dc") }, 1.65, "Task complete. I fixed one button. The house is on fire."),
        "droid" => (Person { build: 0.7, trunk: 0.7, tall: 0.5, head: 1.3, ..Person::robot("#f0b838", "#ff7a5c") }, 1.7, "Hello! Where are we going? Can I come too?"),
        "giant" => (Person { build: 1.8, muscle: 1.0, head: 0.8, style: Hair::Short, beard: true, wear: Wear::Tee, top: cloth("#4c5878"), ..base }, 1.8, "Who stepped on my flower? It was a good flower."),
        "bear" => (Person { build: 1.55, head: 1.12, wear: Wear::Hoodie, top: cloth("#d8703c"), ..Person::beast(Beast::bear(), "#94623f") }, 1.7, "I only took a nap. Why is it spring already?"),
        "cat" => (Person { head: 1.25, wear: Wear::Sweater, top: cloth("#e8b83c"), ..Person::beast(Beast::cat(), "#6c7088") }, 1.8, "The bowl is empty. I can see the bottom. Do something!"),
        "mouse" => (Person { head: 1.5, tall: 0.5, build: 0.8, wear: Wear::Tee, top: cloth("#4a8cd0"), ..Person::beast(Beast::mouse(), "#b0aab8") }, 1.6, "Is the cat gone? Are you sure? Look again, please!"),
        "duck" => (Person { head: 1.5, tall: 0.5, build: 1.3, top: cloth("#3f8fc4"), ..Person::beast(Beast::duck(), "#ffdc5c") }, 1.75, "No, no, no! That is my bread. Bring it back!"),
        "bird" => (Person { head: 1.4, tall: 0.45, build: 1.1, top: cloth("#6a4a8c"), ..Person::beast(Beast::owl(), "#c89a5c") }, 1.75, "Good morning! Wake up, wake up! The sun is here!"),
        _ => (Person { top: Mat::new("#dfe6ff").shade("#a9b4e4", "#6c74b8").rough(0.1), ..Person::thing(Thing { paint: sheet, face: [0.0, -224.0, 1.0], flat: false, arms: p(100.0, -170.0) }) }, 2.0, "I live in this wall. Do not be afraid. It is cold here."),
    }
}
fn turns() -> &'static Vec<Turn> {
    static ALL: OnceLock<Vec<Turn>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut from = 0.0;
        Throat::all()
            .into_iter()
            .map(|(name, throat)| {
                let (who, size, text) = hero(name);
                let talk = Talk::words(text, 0.0).murmur(&throat);
                let long = talk.seconds() + 2.0 * REST;
                from += long;
                Turn { name, who, size, talk, from: from - long, long }
            })
            .collect()
    })
}
fn act(n: &Turn, t: f32) -> Pose {
    // the face at one height whoever it is: as deep below the picture as the legs are long
    let at = |y: f32| Pose::stand(p(W * 0.3, y), n.size, 0.35);
    let y = H * 0.5 + (H - n.who.face_at(&at(H))[1]);
    n.talk.on(at(y).alive(t, 0.0), t - n.from - REST)
}
fn scene(t: f32, scale: f32) -> Art {
    let i = turns().iter().rposition(|n| t >= n.from).unwrap_or(0);
    let n = &turns()[i];
    let mut a = Art::new(W as usize, H as usize, scale);
    a.time = t;
    a.ambient = [0.5, 0.48, 0.55];
    a.lamps = vec![Lamp { at: [W * 0.75, -100.0, 800.0], color: [1.0, 0.93, 0.8], power: 1.0, reach: 2600.0 }];
    let c = hex(["#f0b45c", "#7cc4b0", "#e88a78", "#8c9cd8", "#c89ac8"][i % 5]);
    a.fill(&board(0.0, 0.0, W, H, 0.0, 1), |q| (mixc(c, [1.0, 0.97, 0.9], 0.45 * q[0] / W), 1.0));
    a.glow(p(W * 0.3, H * 0.5), 620.0, [1.0, 0.95, 0.8], 0.45);
    a.steady(1 + i as i32, |a| n.who.draw(a, t, |t| act(n, t)));
    static FONT: OnceLock<Font> = OnceLock::new();
    let f = FONT.get_or_init(|| Font::find("sans bold"));
    for (k, l) in f.letters(n.name, p(W * 0.74, H * 0.42), if n.name.len() > 7 { 130.0 } else { 170.0 }).iter().enumerate() {
        let u = t - n.from - 0.04 * k as f32 + if i == 0 { 1.0 } else { 0.0 };
        let s = if u <= 0.0 { 0.0 } else { 1.0 - (-u * 11.0).exp() * (u * 17.0).cos() };
        if s > 0.02 {
            a.with(Aff::at(l.at, 0.0, s, s), |a| a.steady(40 + k as i32, |a| a.glyph(l, &Mat::new("#fff6e4").round(12.0), 7.0)));
        }
    }
    if let Some(l) = n.talk.line(t - n.from - REST, 22) {
        let text: Vec<&str> = l.words.iter().map(|w| w.2.as_str()).collect();
        for g in f.letters(&text.join(" "), p(W * 0.74, H * 0.6), 62.0) {
            a.with(Aff::at(g.at, 0.0, 1.0, 1.0), |a| a.glyph(&g, &Mat::new("#3a2a44"), 0.0));
        }
    }
    a.finish(0.45, 0.04, 0.3, (t * 12.0) as i32);
    a
}
fn main() {
    let end = turns().last().map_or(1.0, |n| n.from + n.long);
    Film { width: W as usize, height: H as usize, fps: 60, seconds: end, look: look("cartoon") }.run(scene, || {
        let mut s = Sound::new(end);
        for n in turns() {
            s.voice(&n.talk, n.from + REST);
        }
        Some(s)
    });
}
