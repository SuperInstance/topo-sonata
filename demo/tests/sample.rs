//! The progressions on the page must show what its captions say.
use serde_json::{json, Value};
use topo_sonata_demo::answer;

/// The progressions are read from the page itself, so the two cannot drift apart.
fn shape(name: &str) -> Value {
    let page = include_str!("../web/index.html");
    let read = |from: &str| -> Value {
        let (_, rest) = page.split_once(from).unwrap();
        serde_json::from_str(rest.split_once(";\n").unwrap().0).unwrap()
    };
    let (songs, kinds) = (read("const SONGS = "), read("const KINDS = "));
    let names = [
        "C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B",
    ];
    let chords: Vec<Value> = songs[name]["chords"]
        .as_str()
        .unwrap()
        .split(' ')
        .map(|c| {
            let root = (0..12)
                .filter(|&i| c.starts_with(names[i]))
                .max_by_key(|&i| names[i].len())
                .unwrap();
            let steps = kinds[&c[names[root].len()..]]["steps"].as_array().unwrap();
            steps
                .iter()
                .map(|s| json!((root as u64 + s.as_u64().unwrap()) % 12))
                .collect()
        })
        .collect();
    answer(&json!({ "chords": chords }))
}

fn last(a: &Value) -> [u64; 3] {
    let s = a["steps"].as_array().unwrap().last().unwrap();
    ["pieces", "loops", "hollows"].map(|k| s[k].as_u64().unwrap())
}

#[test]
fn four_common_chords_leave_no_loop() {
    assert_eq!(last(&shape("pop")), [1, 0, 0]);
}

#[test]
fn the_seven_chords_of_c_close_into_one_ring_at_the_sixth() {
    let a = shape("ring");
    assert_eq!(last(&a), [1, 1, 0]);
    assert_eq!(a["loops"], json!([{"born": 5.0, "died": null}]));
}

#[test]
fn one_wide_chord_fills_the_ring() {
    let a = shape("filled");
    assert_eq!(last(&a), [1, 0, 0]);
    assert_eq!(a["loops"], json!([{"born": 5.0, "died": 7.0}]));
}

#[test]
fn all_24_chords_make_the_surface_of_a_ring_doughnut() {
    assert_eq!(last(&shape("all")), [1, 2, 1]);
}

#[test]
fn odd_input_is_answered_not_a_crash() {
    for q in [
        json!(null),
        json!({"chords": []}),
        json!({"chords": [[], ["x"], [-1], [99, 99]]}),
    ] {
        answer(&q);
    }
}
