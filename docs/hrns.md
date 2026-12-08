<samp>[← $JJDEV terminal](../README.md)</samp>

# $HRNS · trading-harness

A self-hosted Rust agent harness for trading. The LLM researches and proposes; a deterministic risk engine with no LLM decides.

<img src="../assets/positions/hrns.svg" width="100%" alt="$HRNS trading-harness, shadow mode. 247 tests, 9 risk gates, 1 of 15 agent tools can act, 13 crates.">

## How it works

<img src="../assets/arch/hrns.svg" width="100%" alt="$HRNS architecture diagram">

- **The LLM never places an order.** Its one acting tool, `propose_order`, emits an intent that must carry a structured thesis and exit plan. A separate engine with no LLM checks it against nine risk gates, a kill switch and optional human approval.
- **A cheap funnel in front of expensive attention.** Numeric scans of the whole US market find *where* the action is; the model only decides *whether* it's a trade.
- **It learns, with a human in the loop.** Outcomes score memories, recurring patterns become lessons, and a nightly "dreaming" pass drafts new skills that go live only after I approve them.
- **Shadow mode by default.** Every decision is scored against baselines before any of it touches real money.

<samp>[← $JJDEV terminal](../README.md)</samp>
