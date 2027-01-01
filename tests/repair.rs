use topo_sonata::contrapuntal::{check_parallel_fifths, chord_intervals};
use topo_sonata::genre_betti::{classify_genre, Genre};
use topo_sonata::*;

fn c(n: &[u32]) -> Chord {
    Chord { notes: n.to_vec() }
}

#[test]
fn unsorted_chords_do_not_underflow() {
    assert_eq!(chord_intervals(&c(&[7, 0]))[0].interval, 7);
}

#[test]
fn contrary_motion_and_other_voices_are_not_parallel_fifths() {
    // Both voices are a fifth apart before and after, moving apart in register.
    assert!(!check_parallel_fifths(&c(&[60, 67]), &c(&[55, 74])));
    // The fifth moves from voices 0 and 1 to voices 1 and 2.
    assert!(!check_parallel_fifths(&c(&[60, 67, 70]), &c(&[61, 65, 72])));
}

#[test]
fn a_chord_with_many_notes_is_bounded() {
    let many: Vec<u32> = (0..40).collect();
    assert_eq!(progression_to_complex(&[c(&many)]).simplices.len(), 4095);
    let all: Vec<u32> = (0..12).collect();
    assert_eq!(voice_leading_distance(&c(&all), &c(&all)), 0.0);
}

#[test]
fn an_empty_chord_is_not_close_to_c() {
    assert!(voice_leading_distance(&c(&[]), &c(&[0])).is_infinite());
}

#[test]
fn nothing_has_no_genre() {
    let empty = betti_numbers(&progression_to_complex(&[]));
    assert_eq!(classify_genre(&empty), Genre::Unknown);
}

#[test]
fn a_short_filtration_is_not_a_panic() {
    let complex = progression_to_complex(&[c(&[0, 4])]);
    let f = Filtration {
        complex,
        values: vec![0.0],
    };
    assert!(compute_persistence(&f).is_empty());
}

// Voice leading against trying every assignment.
#[test]
fn distance_matches_all_assignments() {
    fn best(a: &[u32], b: &mut Vec<u32>) -> f64 {
        let Some((&x, rest)) = a.split_first() else {
            return 0.0;
        };
        let mut min = f64::INFINITY;
        for i in 0..b.len() {
            let y = b.remove(i);
            let d = (x.abs_diff(y)).min(12 - x.abs_diff(y)) as f64;
            min = min.min(d + best(rest, b));
            b.insert(i, y);
        }
        min
    }
    for seed in 1u32..300 {
        let a: Vec<u32> = (0..12)
            .filter(|i| (seed * 37) >> (i % 9) & 1 == 1)
            .take(5)
            .collect();
        let b: Vec<u32> = (0..12)
            .filter(|i| (seed * 91) >> (i % 7) & 1 == 1)
            .take(5)
            .collect();
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let n = a.len().max(b.len());
        let pad = |v: &[u32]| {
            let mut v = v.to_vec();
            v.resize(n, *v.last().unwrap());
            v
        };
        assert_eq!(
            voice_leading_distance(&c(&a), &c(&b)),
            best(&pad(&a), &mut pad(&b))
        );
    }
}

#[test]
fn too_many_simplices_are_refused() {
    let same = vec![c(&[0]); 40];
    assert!(topo_sonata::voice_lead::vietoris_rips(&same, 1.0).is_none());
}
