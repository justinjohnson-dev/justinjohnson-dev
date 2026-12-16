<!--
  $JJDEV terminal. The SVGs under assets/ are rendered by generator/ (Rust) from
  content.toml, data/feeds/*.json (aggregates each repo pushes about itself)
  and the public contribution calendar. Edit layout here and copy in content.toml.
-->

<p align="center">
  <img src="assets/hero.svg" width="100%" alt="JUSTIN JOHNSON. Software engineer building agentic trading systems. A terminal types an agent trace: scan, research, thesis and exit plan, nine risk gates, a shadow fill. A ticker tape scrolls live stats from my private repos.">
</p>

<a href="https://jdjbuilds.dev"><img src="assets/board.svg" width="100%" alt="Open positions, five private repos, aggregates only. $JDJ jdjbuilds, live site (featured): my portfolio site, built as a code editor. $HRNS trading-harness, shadow mode: a Rust agent harness where the LLM proposes and a deterministic risk engine decides. $FWD Forward Pass, pre-launch: a 3D walk through the inside of a transformer. $OPTI OptiTrade AI, personal desk: a rules-based options and futures desk. $NEST Project Nest, invite-only: a private family journal. Each row shows weekly candles of lines, all files. Links to jdjbuilds.dev."></a>

<details>
<summary><samp>how each position works</samp></summary>
<br>

**$JDJ · jdjbuilds** · [jdjbuilds.dev →](https://jdjbuilds.dev)

- **Every page is a file.** One manifest drives the Explorer, the tabs, the ⌘K palette and the sitemap, so adding a page means adding one entry.
- **Walkthroughs you can play.** Each project page sends a packet along the system's signal path; each part lights up as it arrives, and the one step that can act gets a beat of its own.
- **One rule across the projects.** The model proposes; deterministic code decides.
- **Checked like a product.** Typecheck, lint and unit tests on every commit, plus Playwright end-to-end tests with axe accessibility checks.

**$HRNS · trading-harness**

<img src="assets/arch/hrns.svg" width="100%" alt="$HRNS architecture diagram">

- **The LLM never places an order.** Its one acting tool, `propose_order`, emits an intent that must carry a structured thesis and exit plan. A separate engine with no LLM checks it against nine risk gates, a kill switch and optional human approval.
- **A cheap funnel in front of expensive attention.** Numeric scans of the whole US market find *where* the action is; the model only decides *whether* it's a trade.
- **It learns, with a human in the loop.** Outcomes score memories, recurring patterns become lessons, and a nightly "dreaming" pass drafts new skills that go live only after I approve them.
- **Shadow mode by default.** Every decision is scored against baselines before any of it touches real money.

**$FWD · Forward Pass**

- **One sentence, nineteen steps.** You follow "The protocol for tools is" through a small transformer and operate each part as you reach it: attention, the MLP, sampling, ablation, training, fine-tuning, chat and tool use. It is written for software engineers: each step says where you meet that part in your own work.
- **A model that really computes.** Its weights are written by hand so they can be read; the forward pass through them runs in the browser, so switching a part off runs it again without that part.
- **Every number says where it came from.** Each figure is labelled illustrative, computed or cited.
- **Nothing depends on seeing the 3D.** The whole walk works by keyboard, and carries on as text where WebGL is missing.

**$OPTI · OptiTrade AI**

<img src="assets/arch/opti.svg" width="100%" alt="$OPTI nightly loop diagram">

- **The rules don't drift.** Each scanner's core math is versioned and locked by tests; when I take a trade its levels are frozen, so exits are judged against the original plan.
- **Missing data is flagged, never guessed.** An unknown price, quote or earnings date shows as unknown instead of a made-up number.
- **The system and I are scored separately.** Strategy trades and my own trades live in separate books, so I can tell whether the system is good or I am.
- **Numbers come from code, not AI.** Claude writes research memos that can only cite computed figures.

**$NEST · Project Nest**

- **Privacy first.** Photos are re-encoded in the browser to strip camera metadata, and videos are compressed client-side before upload.
- **Media stays private.** Files live in private blob storage and are served only through short-lived signed links.
- **Held to a standard.** Self-assessed against OWASP ASVS 5.0 Level 2.
- **A scene that grows.** Three.js and React Three Fiber, with reduced-motion and no-WebGL fallbacks.

</details>

<img src="assets/chart.svg" width="100%" alt="$JJX composite chart: weekly candles of total lines added (all files) across all my repos, stacked by repo, with IPO flags where each project started, weekly GitHub contributions as volume and weekly lines deleted below.">

<details>
<summary><samp>how this README works</samp></summary>
<br>

- Each repo runs a small workflow ([template](feeds/profile-feed.yml)) on every merge and once a day. It computes aggregates about itself (lines added and deleted, commit and PR counts, bytes per language) and pushes one JSON file to [`data/feeds/`](data/feeds). Nothing else leaves those repos: no code, file names or commit messages. A repo that keeps its history private publishes once a month instead, never on a merge, and only rounded totals: every version of a feed stays in this repo's history, so publishing more often would show when the work happened.
- A repo with a row on the board is a position in [`content.toml`](content.toml). Any other feed counts toward the totals only. [`feeds/rollout.sh`](feeds/rollout.sh) adds the workflow to a repo and lists the repos that lack it.
- At the opening and closing bell, and whenever a feed arrives, [a GitHub Action](.github/workflows/tick.yml) builds [`generator/`](generator), a small Rust binary, and re-renders every SVG here along with [`data/site.json`](data/site.json), the same numbers for [jdjbuilds.dev](https://jdjbuilds.dev). An hourly run commits only when a figure changed. Market status is computed in New York time.
- This repo holds no secrets.

</details>

<p align="center"><sub><samp>Not financial advice. Past commits do not guarantee future commits.<br>Last tick: <!--TICK-->2026-12-16 03:58 UTC<!--/TICK--></samp></sub></p>
