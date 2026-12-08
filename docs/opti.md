<samp>[← $JJDEV terminal](../README.md)</samp>

# $OPTI · OptiTrade AI

My rules-based trading desk for options and futures. The math makes the calls; AI explains the results but never picks the trade.

<img src="../assets/positions/opti.svg" width="100%" alt="$OPTI OptiTrade AI, personal desk. 8 strategies, 25 futures markets, nightly position trackers.">

## How it works

<img src="../assets/arch/opti.svg" width="100%" alt="$OPTI nightly loop diagram">

- **The rules don't drift.** Each scanner's core math is versioned and locked by tests; when I take a trade its levels are frozen, so exits are judged against the original plan.
- **Missing data is flagged, never guessed.** An unknown price, quote or earnings date shows as unknown instead of a made-up number.
- **The system and I are scored separately.** Strategy trades and my own trades live in separate books, so I can tell whether the system is good or I am.
- **Numbers come from code, not AI.** Claude writes research memos that can only cite computed figures.

<samp>[← $JJDEV terminal](../README.md)</samp>
