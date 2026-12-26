//! The cars have to move, and the computer drivers have to drive, as in the C game, bit by bit and on
//! every processor. The checksums come from the files in race/ of the C code as they were before the
//! port, run with the same scenarios.

mod scenario;
use scenario::drawing::{MadeUpFiles, Scene};
use scenario::*;

/// Each line of a file is a scenario with a checksum after every so many steps.
const EVERY: usize = 100;

fn check(golden: &str, state: impl Fn(&Scenario) -> String, step: impl Fn(&mut Scenario, usize)) {
    assert_eq!(golden.lines().count(), 24);
    for line in golden.lines() {
        let mut numbers = line.split(' ');
        let seed = numbers.next().unwrap().parse().unwrap();
        let mut scenario = Scenario::new(seed);
        for (i, expected) in numbers.enumerate() {
            for number in i * EVERY..(i + 1) * EVERY {
                step(&mut scenario, number);
            }
            let checksum = format!("{:016x}", scenario.checksum(state(&scenario)));
            assert_eq!(checksum, expected, "scenario {seed} differs before step {}", (i + 1) * EVERY);
        }
    }
}

#[test]
fn cars_move_as_in_the_c_game() {
    check(include_str!("car_physics.golden"), Scenario::state, |scenario, step| {
        scenario.prepare_step(step);
        scenario.step();
    });
}

#[test]
fn computers_drive_as_in_the_c_game() {
    check(include_str!("computer_driver.golden"), Scenario::state, |scenario, step| {
        scenario.prepare_step(step);
        let balance = scenario.prepare_drivers(step);
        scenario.drive(balance);
        scenario.step();
    });
}

#[test]
fn weapons_people_and_power_ups_are_as_in_the_c_game() {
    check(include_str!("weapons.golden"), Scenario::world_state, |scenario, step| {
        scenario.prepare_step(step);
        let balance = scenario.prepare_drivers(step);
        let power_ups = scenario.prepare_world(step);
        scenario.whole_step(balance, power_ups);
    });
}

#[test]
fn races_go_on_as_in_the_c_game() {
    check(include_str!("race.golden"), Scenario::race_state, |scenario, picture| {
        if picture == 0 {
            scenario.use_laps();
        }
        if picture.is_multiple_of(PICTURES_OF_RACE) {
            if picture > 0 {
                scenario.end_race(picture.is_multiple_of(2 * PICTURES_OF_RACE));
            }
            scenario.prepare_race();
            scenario.start_race();
        }
        let next = scenario.prepare_picture(picture);
        scenario.run_picture(next);
    });
}

#[test]
fn pictures_are_as_in_the_c_game() {
    const PICTURES: usize = 50; // for each checksum
    for (seed, line) in include_str!("drawing.golden").lines().enumerate() {
        let track = ["TR0", "TR1", "TR2"][seed % 3];
        let mut scene = Scene::new(seed as u32, &mut MadeUpFiles, track, seed % 2 == 1);
        for (i, expected) in line.split(' ').enumerate() {
            for number in i * PICTURES..(i + 1) * PICTURES {
                scene.prepare(number);
                scene.draw();
                scene.show();
                scene.slide_status_bar();
            }
            let checksums = format!("{:016x}{:016x}", scene.checksum(), scene.checksum_of_transitions(i));
            assert_eq!(checksums, expected, "scene {seed} differs before picture {}", (i + 1) * PICTURES);
        }
    }
}
