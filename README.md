# citrussus.github.io

> "What am I supposed to do, provide a tagline?"

My personal website; A developer portfolio, art gallery and some fun extras ;3

All content on this site is paw-written; AI-assistance is limited to me asking dumb questions.

```txt
Z    .    .
 z   |\__/:       ....   ..
  o__/_ _\/-----:'    '.: :
   \_____>    ./  \.  .'   :
      \_:____m___./ '..:..'
```

## Building and running locally

> Requires x86_64 Linux, Rust (`cargo`) and `wasm-bindgen-cli`

```bash
# Build the site
cargo run -p cargo-fops -- build --release

# Serve the site
python -m http.server 6767 target/site

# Open http://localhost:6767 in your browser
```
