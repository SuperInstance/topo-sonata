# Demo page

Play a chord progression and watch the shape it builds on a circle of twelve notes: which notes are
joined, where a loop appears, and which chord fills it.

It is also an example to copy: `src/lib.rs` follows a progression one chord at a time with
`betti_numbers`, `build_filtration` and `compute_persistence`.

```sh
rustup target add wasm32-unknown-unknown
./demo/build.sh
python3 -m http.server -d demo/site   # then open http://localhost:8000
```

`cargo test` in this folder checks that the examples show what the page says they show.

The page is published by hand: run the "Demo page" workflow with `publish` ticked. Nothing publishes
it automatically.
