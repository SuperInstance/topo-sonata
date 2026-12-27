# Changelog

## 0.2.0

- Parallel fifths and octaves are checked per voice pair and need motion in the same direction. Unsorted chords no longer underflow.
- Large chords and large chord sets no longer overflow or run without end. `vietoris_rips` and `voice_leading_topology` return `Option`.
- An empty chord is infinitely far from a non-empty one; an empty complex has no genre; invalid filtrations give no barcodes.
- Documentation no longer says a cadence removes every loop.
