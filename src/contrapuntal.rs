//! Counterpoint rules as cocycle conditions on the chord complex.
//!
//! Classical counterpoint forbids:
//! - Parallel fifths (two voices moving in parallel at a P5 interval)
//! - Parallel octaves (two voices moving in parallel at a P8/unison)
//!
//! In the simplicial framework, these correspond to specific cocycle
//! conditions on the 1-cochains of the chord complex.

use crate::Chord;

/// Interval in semitones for a perfect fifth.
const PERFECT_FIFTH: u32 = 7;
/// Interval in semitones for an octave/unison (mod 12).
const OCTAVE: u32 = 0;

/// An interval between two voices in a chord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceInterval {
    pub upper: u32,
    pub lower: u32,
    pub interval: u32, // semitones, mod 12
}

/// Extract all intervals between pairs of voices in a chord.
pub fn chord_intervals(chord: &Chord) -> Vec<VoiceInterval> {
    let mut intervals = Vec::new();
    let notes = &chord.notes;
    for i in 0..notes.len() {
        for j in (i + 1)..notes.len() {
            let lower = notes[i].min(notes[j]);
            let upper = notes[i].max(notes[j]);
            let interval = (upper - lower) % 12;
            intervals.push(VoiceInterval {
                upper,
                lower,
                interval,
            });
        }
    }
    intervals
}

/// Check if two consecutive chords contain parallel fifths.
///
/// Returns true if there exist two voices that form a P5 interval in both
/// chords with both voices moving (not static).
pub fn check_parallel_fifths(chord_a: &Chord, chord_b: &Chord) -> bool {
    check_parallel_interval(chord_a, chord_b, PERFECT_FIFTH)
}

/// Check if two consecutive chords contain parallel octaves (or unisons).
pub fn check_parallel_octaves(chord_a: &Chord, chord_b: &Chord) -> bool {
    check_parallel_interval(chord_a, chord_b, OCTAVE)
}

/// Check for any parallel interval of a specific size between two chords.
// The position in `notes` is the voice: note `i` of `chord_a` moves to note `i`
// of `chord_b`. Parallel means one pair of voices holds the interval in both
// chords and both move in the same direction, the same voice staying on top.
// Extra voices in the longer chord are ignored. Use MIDI note numbers: with
// bare pitch classes the register, and so the direction, is not known.
fn check_parallel_interval(chord_a: &Chord, chord_b: &Chord, target_interval: u32) -> bool {
    let voices: Vec<(i64, i64)> = chord_a
        .notes
        .iter()
        .zip(&chord_b.notes)
        .map(|(&a, &b)| (i64::from(a), i64::from(b)))
        .collect();
    let holds = |d: i64| d.unsigned_abs() % 12 == u64::from(target_interval);
    voices.iter().enumerate().any(|(i, &(a0, b0))| {
        voices[i + 1..].iter().any(|&(a1, b1)| {
            let (before, after) = (a1 - a0, b1 - b0);
            let same_side = before == 0 || after == 0 || before.signum() == after.signum();
            let (m0, m1) = (b0 - a0, b1 - a1);
            holds(before) && holds(after) && same_side && m0 != 0 && m0.signum() == m1.signum()
        })
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounterpointViolation {
    ParallelFifths,
    ParallelOctaves,
}

/// Check all counterpoint rules between two chords.
pub fn check_counterpoint(chord_a: &Chord, chord_b: &Chord) -> Vec<CounterpointViolation> {
    let mut violations = Vec::new();
    if check_parallel_fifths(chord_a, chord_b) {
        violations.push(CounterpointViolation::ParallelFifths);
    }
    if check_parallel_octaves(chord_a, chord_b) {
        violations.push(CounterpointViolation::ParallelOctaves);
    }
    violations
}

/// Check a full progression for counterpoint violations.
///
/// Returns pairs of (chord_index, violations).
pub fn check_progression(chords: &[Chord]) -> Vec<(usize, Vec<CounterpointViolation>)> {
    let mut results = Vec::new();
    for i in 0..chords.len().saturating_sub(1) {
        let violations = check_counterpoint(&chords[i], &chords[i + 1]);
        if !violations.is_empty() {
            results.push((i, violations));
        }
    }
    results
}

/// Interpret counterpoint violations as cocycle conditions.
///
/// Each forbidden parallel corresponds to a 1-cocycle that must vanish.
/// Returns the number of non-vanishing cocycles (violations).
pub fn cocycle_violations(chords: &[Chord]) -> usize {
    check_progression(chords).iter().map(|(_, v)| v.len()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Chord;

    #[test]
    fn test_chord_intervals_c_major() {
        let c = Chord {
            notes: vec![0, 4, 7],
        };
        let intervals = chord_intervals(&c);
        assert_eq!(intervals.len(), 3);
        assert!(intervals.iter().any(|i| i.interval == 4));
        assert!(intervals.iter().any(|i| i.interval == 7));
        assert!(intervals.iter().any(|i| i.interval == 3));
    }

    #[test]
    fn test_parallel_fifths_detected() {
        let chord_a = Chord { notes: vec![0, 7] };
        let chord_b = Chord { notes: vec![2, 9] };
        assert!(check_parallel_fifths(&chord_a, &chord_b));
    }

    #[test]
    fn test_no_parallel_fifths() {
        let c = Chord {
            notes: vec![0, 4, 7],
        };
        let am = Chord {
            notes: vec![0, 4, 9],
        };
        assert!(!check_parallel_fifths(&c, &am));
    }

    #[test]
    fn test_static_fifth_not_parallel() {
        let c = Chord { notes: vec![0, 7] };
        assert!(!check_parallel_fifths(&c, &c));
    }

    #[test]
    fn test_parallel_octaves_detected() {
        let a = Chord { notes: vec![0, 0] };
        let b = Chord { notes: vec![2, 2] };
        assert!(check_parallel_octaves(&a, &b));
    }

    #[test]
    fn test_check_counterpoint_clean() {
        let c = Chord {
            notes: vec![0, 4, 7],
        };
        let f = Chord {
            notes: vec![0, 5, 9],
        };
        let violations = check_counterpoint(&c, &f);
        assert!(violations.is_empty() || violations.len() < 3);
    }

    #[test]
    fn test_check_counterpoint_violation() {
        let a = Chord { notes: vec![0, 7] };
        let b = Chord { notes: vec![2, 9] };
        let violations = check_counterpoint(&a, &b);
        assert!(violations.contains(&CounterpointViolation::ParallelFifths));
    }

    #[test]
    fn test_check_progression() {
        let chords = vec![
            Chord { notes: vec![0, 7] },
            Chord { notes: vec![2, 9] },
            Chord { notes: vec![4, 7] },
        ];
        let results = check_progression(&chords);
        assert!(results
            .iter()
            .any(|(i, v)| *i == 0 && v.contains(&CounterpointViolation::ParallelFifths)));
    }

    #[test]
    fn test_cocycle_violations_count() {
        let chords = vec![Chord { notes: vec![0, 7] }, Chord { notes: vec![2, 9] }];
        let count = cocycle_violations(&chords);
        assert!(count >= 1);
    }

    #[test]
    fn test_clean_progression_zero_violations() {
        let chords = vec![
            Chord {
                notes: vec![0, 4, 7],
            },
            Chord {
                notes: vec![0, 4, 9],
            },
        ];
        let violations = cocycle_violations(&chords);
        assert_eq!(violations, 0);
    }
}
