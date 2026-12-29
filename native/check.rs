include!("lib.rs");

fn visible(info: [f32; 14]) {
    assert!(info.into_iter().all(f32::is_finite));
    assert!(info[2] <= 600. && info[3] <= 564.);
    assert!(info[6] > 0. && info[7] == 0.);
    assert!(info[8] >= 0. && info[8] < info[10] && info[10] <= info[2]);
    assert!(info[9] >= 0. && info[9] < info[11] && info[11] <= info[3]);
}

fn main() {
    let json = catalog::catalog();
    assert!(json.is_ascii());
    assert_eq!(
        json,
        include_str!("../app/src/main/assets/catalog.json").trim()
    );
    assert!(Scene::new(-1, 0, 0, 0).is_none());
    assert!(Scene::new(22, 0, 0, 0).is_none());
    assert!(!json.contains(r#""id":"pig""#));
    assert!(Scene::new(0, -1, 0, 0).is_none());
    assert!(Scene::new(0, 0, 100, 0).is_none());
    assert_eq!(straight(0xff332211), 0xff112233);
    assert_eq!(straight(0x80204080), 0x80ff8040);
    let mut coats = 0;
    let mut moves = 0;
    let mut voices = 0;
    let mut species_count = 0;
    for (i, s) in Species::ALL.into_iter().enumerate() {
        if s.id() == "pig" { continue; }
        species_count += 1;
        let n = s.blueprint().coats.len();
        for c in 0..n.max(Accessory::ALL.len()) {
            let a = c % Accessory::ALL.len();
            let mut scene = Scene::new(i as i32, (c % n) as i32, a as i32, 123).unwrap();
            let (frame, _) = scene.step(0.1, 0., 0., 0, 0., 1., 25., -1, 64, (c % 3) as i32, false);
            visible(frame);
            if c < n {
                coats += 1;
            }
            if c == 0 {
                for (j, m) in s.habits().moves.iter().enumerate() {
                    let (frame, samples) =
                        scene.step(0.1, 0., 0., 16, 0., 1., 25., j as i32, 56, 0, true);
                    visible(frame);
                    assert_eq!(scene.pet.mood(), Some(m.mood));
                    assert!(samples.len() <= 60000);
                    if m.sound.is_some() {
                        assert!(samples.iter().any(|x| *x != 0));
                        voices += 1;
                    }
                    moves += 1;
                }
            }
        }
    }
    println!(
        "{} species, {} coats, {} moves, {} voiced moves, all accessory and outline options",
        species_count,
        coats,
        moves,
        voices
    );
    let mut scene = Scene::new(0, 0, 0, 89).unwrap();
    let (frame, _) = scene.step(0.05, 0., 0., 16, 0., 1., 25., -1, 240, 0, false);
    visible(frame);
    let mut at = vec2(0., 0.);
    for _ in 0..80 {
        let (frame, _) = scene.step(
            0.05,
            4. - at.x,
            2. - at.y,
            1,
            0.,
            1.5,
            25.,
            -1,
            48,
            0,
            false,
        );
        visible(frame);
        at += vec2(frame[0], frame[1]);
    }
    assert!(at.x > 2. && at.y > 0.5);
    for _ in 0..16 {
        scene.step(0.25, 0., 0., 8, 0., 1., 25., -1, 48, 0, false);
    }
    assert!(scene.pet.hidden());
    for _ in 0..12 {
        scene.step(0.25, 0., 0., 0, 0., 1., 25., -1, 48, 0, false);
    }
    assert!(!scene.pet.hidden());
    println!("motion, hiding and recall passed");
}
