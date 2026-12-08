<samp>[← $JJDEV terminal](../README.md)</samp>

# How this page works

- Each private repo runs a small workflow ([template](../feeds/profile-feed.yml)) that computes aggregates about itself (weekly lines added and deleted, commit and PR counts, bytes per language) and pushes one JSON file to [`data/feeds/`](../data/feeds). Nothing else leaves those repos: no code, file names or commit messages.
- At the opening and closing bell, [a GitHub Action](../.github/workflows/tick.yml) builds [`generator/`](../generator), a small Rust binary, and re-renders every SVG on this profile. Market status is computed in New York time.
- This repo holds no secrets.

<samp>[← $JJDEV terminal](../README.md)</samp>
