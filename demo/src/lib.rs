//! Follows the shape a chord progression builds, one chord at a time.
//! The page calls `answer` through the three small functions at the bottom.
use serde_json::{json, Value};
use topo_sonata::{
    betti_numbers, build_filtration, compute_persistence, progression_to_complex, Chord,
};

/// The most chords the page asks about at once.
pub const MAX_CHORDS: usize = 48;

/// `question` is `{"chords": [[0, 4, 7], ...]}`, notes counted in semitones from C.
pub fn answer(question: &Value) -> Value {
    let chords: Vec<Chord> = question["chords"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_CHORDS)
        .map(|c| Chord {
            notes: c
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|n| Some((n.as_u64()? % 12) as u32))
                .collect(),
        })
        .filter(|c: &Chord| !c.notes.is_empty())
        .collect();
    // The shape after each chord: pieces, loops, hollows.
    let steps: Vec<Value> = (1..=chords.len())
        .map(|n| {
            let mut counts = betti_numbers(&progression_to_complex(&chords[..n])).betti;
            counts.resize(3.max(counts.len()), 0);
            json!({"pieces": counts[0], "loops": counts[1], "hollows": counts[2]})
        })
        .collect();
    // When each part first appears, and how long each loop lasts.
    let filtration = build_filtration(&chords);
    let part = |size: usize| -> Vec<Value> {
        let parts = filtration.complex.simplices.iter().zip(&filtration.values);
        parts
            .filter(|(s, _)| s.len() == size)
            .map(|(s, born)| json!({"notes": s, "born": born}))
            .collect()
    };
    let loops: Vec<Value> = compute_persistence(&filtration)
        .iter()
        .filter(|b| b.dimension == 1)
        .flat_map(|b| &b.bars)
        .map(|&(born, died)| json!({"born": born, "died": died.is_finite().then_some(died)}))
        .collect();
    json!({"steps": steps, "notes": part(1), "pairs": part(2), "triples": part(3), "loops": loops})
}

// How the page reaches `answer`: it asks for room, writes a question there as JSON, calls
// `run`, and reads back a length (four bytes, little-endian) followed by JSON.

/// Room for `len` bytes, to be handed to `run` with the same `len`.
#[no_mangle]
pub extern "C" fn room(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// # Safety
/// `text` and `len` must come from one call of `room`, and are used up here.
#[no_mangle]
pub unsafe extern "C" fn run(text: *mut u8, len: usize) -> *mut u8 {
    let bytes = Box::from_raw(std::ptr::slice_from_raw_parts_mut(text, len));
    let question = serde_json::from_slice(&bytes).unwrap_or_default();
    let answer = answer(&question).to_string();
    let mut out = (answer.len() as u32).to_le_bytes().to_vec();
    out.extend_from_slice(answer.as_bytes());
    Box::into_raw(out.into_boxed_slice()).cast()
}

/// # Safety
/// `text` must come from `room` or `run`, and `len` must be its full length.
#[no_mangle]
pub unsafe extern "C" fn give_back(text: *mut u8, len: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(text, len)));
}
