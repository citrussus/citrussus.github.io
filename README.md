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

> Requires x86_64 Linux, `cargo` and `wasm-bindgen-cli`

```bash
# Build the site
cargo run -p cargo-fops -- build --release

# Serve the site
python -m http.server 6767 target/site

# Open http://localhost:6767 in your browser
```

## TODO

- [x] (fops) Basic single-page HTML generation
- [x] (fops) Basic multi-page HTML generation
- [x] (cargo-fops) Basic building/running
- [x] (cargo-fops) Rerun on save
- [x] (cargo-fops) Debounce rerunning
- [x] (cargo-fops) Basic reload page on rerun
- [ ] (fops & cargo-fops) Single-module hydration
- [ ] (fops) Ergonomic style/class utilities
- [ ] (fops) CSS Class definitions
- [ ] (fops) CSS Layer support
- [ ] (site) Basic site
- [ ] (fops-ui) Extract common patterns and components
- [ ] (site) Full site content
- [ ] (cargo-fops) Polish reload page on rerun implementation
- [ ] (cargo-fops) Watch directory discovery
- [ ] (cargo-fops) Watch directory args

### Pipe Dream

- [ ] (fops & cargo-fops) Multi-module hydration
- [ ] (fops & cargo-fops) SSR mode
