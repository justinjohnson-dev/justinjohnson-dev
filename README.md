<!--
  $JJDEV terminal. The SVGs under assets/ are rendered by generator/ (Rust) from
  content.toml, data/feeds/*.json (aggregates each private repo pushes about itself)
  and the public contribution calendar. Edit layout here and copy in content.toml.
-->

<p align="center">
  <img src="assets/hero.svg" width="100%" alt="JUSTIN JOHNSON. Software engineer building agentic trading systems, Saint Paul, MN. A terminal types an agent trace: scan, research, thesis and exit plan, nine risk gates, a shadow fill. A ticker tape scrolls live stats from my private repos.">
</p>

<!--ANNUAL-->

<img src="assets/annual/2026.svg" width="100%" alt="Annual report, fiscal year 2026 (preliminary, year to date): 1,080 contributions, 477,068 lines shipped, (116,350) lines retired, 303+ pull requests merged.">

<!--/ANNUAL-->

<samp>▌ OPEN POSITIONS · 4 private repos · aggregates only</samp>

<a href="https://jdjbuilds.dev"><img src="assets/positions/jdj.svg" width="100%" alt="$JDJ jdjbuilds, live site. My portfolio site, built as a code editor: every page is a file, and each project page plays a walkthrough of that system's signal path. Links to jdjbuilds.dev."></a>

<details>
<summary><samp>$JDJ · how it works</samp></summary>
<br>

- **Every page is a file.** One manifest drives the Explorer, the tabs, the ⌘K palette and the sitemap, so adding a page means adding one entry.
- **Walkthroughs you can play.** Each project page sends a packet along the system's signal path; each part lights up as it arrives, and the one step that can act gets a beat of its own.
- **One rule across the projects.** The model proposes; deterministic code decides.
- **Checked like a product.** Typecheck, lint and unit tests on every commit, plus Playwright end-to-end tests with axe accessibility checks.

**[Open jdjbuilds.dev →](https://jdjbuilds.dev)**

</details>

<img src="assets/positions/hrns.svg" width="100%" alt="$HRNS trading-harness, shadow mode. A self-hosted Rust agent harness for trading: the LLM researches and proposes, a deterministic risk engine with no LLM decides. 13 crates, about 30.8k lines of Rust, 247 tests, 9 risk gates, 15 agent tools of which one can act.">

<details>
<summary><samp>$HRNS · how it works</samp></summary>
<br>

<img src="assets/arch/hrns.svg" width="100%" alt="$HRNS architecture diagram">

- **The LLM never places an order.** Its one acting tool, `propose_order`, emits an intent that must carry a structured thesis and exit plan. A separate engine with no LLM checks it against nine risk gates, a kill switch and optional human approval.
- **A cheap funnel in front of expensive attention.** Numeric scans of the whole US market find *where* the action is; the model only decides *whether* it's a trade.
- **It learns, with a human in the loop.** Outcomes score memories, recurring patterns become lessons, and a nightly "dreaming" pass drafts new skills that go live only after I approve them.
- **Shadow mode by default.** Every decision is scored against baselines before any of it touches real money.

</details>

<img src="assets/positions/opti.svg" width="100%" alt="$OPTI OptiTrade AI, personal desk. My rules-based trading desk for options and futures: the math makes the calls, AI explains the results but never picks the trade. 8 strategies, 25 CME futures markets.">

<details>
<summary><samp>$OPTI · how it works</samp></summary>
<br>

<img src="assets/arch/opti.svg" width="100%" alt="$OPTI nightly loop diagram">

- **The rules don't drift.** Each scanner's core math is versioned and locked by tests; when I take a trade its levels are frozen, so exits are judged against the original plan.
- **Missing data is flagged, never guessed.** An unknown price, quote or earnings date shows as unknown instead of a made-up number.
- **The system and I are scored separately.** Strategy trades and my own trades live in separate books, so I can tell whether the system is good or I am.
- **Numbers come from code, not AI.** Claude writes research memos that can only cite computed figures.

</details>

<img src="assets/positions/nest.svg" width="100%" alt="$NEST Project Nest, invite-only. A private family journal: phone-first posts, a shared photo album and an interactive 3D scene that grows a little every day. Chart withheld.">

<details>
<summary><samp>$NEST · how it works</samp></summary>
<br>

- **Privacy first.** Photos are re-encoded in the browser to strip camera metadata, and videos are compressed client-side before upload.
- **Media stays private.** Files live in private blob storage and are served only through short-lived signed links.
- **Held to a standard.** Self-assessed against OWASP ASVS 5.0 Level 2.
- **A scene that grows.** Three.js and React Three Fiber, with reduced-motion and no-WebGL fallbacks.

</details>

<br>

<img src="assets/chart.svg" width="100%" alt="$JJX composite chart: weekly candles of total lines (all files) across my public-facing positions, with weekly GitHub contributions as volume and IPO flags where each project started.">

<img src="assets/heatmap.svg" width="100%" alt="Market map: a treemap of my code by language, sized by bytes and colored by momentum: each project's last four weeks of activity against its own average.">

<!--REPORTS--><!--/REPORTS-->

<details>
<summary><samp>how this README works</samp></summary>
<br>

- Each private repo runs a small workflow ([template](feeds/profile-feed.yml)) that computes aggregates about itself (weekly lines added and deleted, commit and PR counts, bytes per language) and pushes one JSON file to [`data/feeds/`](data/feeds). Nothing else leaves those repos: no code, file names or commit messages.
- At the opening and closing bell, [a GitHub Action](.github/workflows/tick.yml) builds [`generator/`](generator), a small Rust binary, and re-renders every SVG here. Market status is computed in New York time.
- This repo holds no secrets.

</details>

<p align="center"><sub><samp>Not financial advice. Past commits do not guarantee future commits.<br>Last tick: <!--TICK-->2026-12-08 04:55 UTC<!--/TICK--></samp></sub></p>
