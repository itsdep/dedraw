//! Every thing of the catalogue can be drawn from any side and in any look, every place at any hour.
use dedraw::*;
use std::f32::consts::PI;

#[test]
fn every_thing_from_every_side() {
    std::thread::scope(|s| {
        for part in 0..4 {
            s.spawn(move || {
                for (i, (_, name, _)) in THINGS.iter().enumerate().filter(|(i, _)| i % 4 == part) {
                    for j in 0..6 {
                        let it = thing(name).seed(i as i32).state((j % 2) as f32).snow((j % 3) as f32 / 2.0).make();
                        let (lo, hi) = it.bounds();
                        let size = 110.0 / (0..3).map(|i| hi[i] - lo[i]).fold(1.0, f32::max);
                        let mut a = Art::styled(look(LOOKS[(i + j * 5) % 12]), 220, 220, 1.0);
                        a.ambient = [0.5; 3];
                        a.lamps = vec![Lamp { at: [40.0, 0.0, 260.0], color: [1.0; 3], power: 0.8, reach: 700.0 }];
                        a.fill(&board(0.0, 0.0, 220.0, 220.0, 0.0, 1), |_| ([0.5, 0.6, 0.7], 1.0));
                        let bare = a.px.clone();
                        a.stand(&it, p(110.0, 165.0), size, j as f32 * PI / 3.0 + 0.2, 0.3);
                        assert!(a.px.iter().flatten().all(|v| v.is_finite()), "{name}, side {j}");
                        let painted = a.px.iter().zip(&bare).filter(|(p, q)| (0..3).any(|i| (p[i] - q[i]).abs() > 0.03)).count();
                        assert!(painted > 150, "{name} is not there, side {j}: {painted}");
                    }
                }
            });
        }
    });
}

#[test]
fn every_place_at_every_hour() {
    std::thread::scope(|s| {
        for (i, name) in PLACES.iter().enumerate() {
            s.spawn(move || {
                for j in 0..4 {
                    let weather = ["clear", "rain", "snow", "leaves"][(i + j) % 4];
                    let world = place(name).hour(HOURS[j]).season(SEASONS[(i + j) % 4]).weather(weather).seed(j as i32).build(320.0, 180.0, 0.4);
                    let mut a = Art::new(320, 180, 1.0);
                    a.time = j as f32;
                    let mut seen = 0;
                    world.show(&mut a, &world.eye(900.0 * j as f32, j as f32 * 1.7), &mut [([0.0; 3], &mut |_: &mut Art| seen += 1)]);
                    assert_eq!(seen, 1);
                    assert!(a.px.iter().all(|q| q.iter().all(|v| v.is_finite()) && q.iter().sum::<f32>() > 0.0), "{name}, {}", HOURS[j]);
                }
            });
        }
    });
}
